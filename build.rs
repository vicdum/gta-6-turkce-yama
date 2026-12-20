use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_msvc_tool(tool: &str) -> Option<(PathBuf, Option<PathBuf>)> {
    if let Ok(status) = Command::new(tool).arg("/?").output() {
        if status.status.success() || !status.stderr.is_empty() || !status.stdout.is_empty() {
            return Some((PathBuf::from(tool), None));
        }
    }
    let roots = [
        r"C:\Program Files\Microsoft Visual Studio",
        r"C:\Program Files (x86)\Microsoft Visual Studio",
    ];
    let mut best: Option<(String, PathBuf, PathBuf)> = None;
    for root in roots {
        let Ok(years) = std::fs::read_dir(root) else { continue };
        for year in years.flatten() {
            let Ok(editions) = std::fs::read_dir(year.path()) else { continue };
            for ed in editions.flatten() {
                let msvc_dir = ed.path().join("VC").join("Tools").join("MSVC");
                let Ok(vers) = std::fs::read_dir(&msvc_dir) else { continue };
                for ver in vers.flatten() {
                    let ver_name = ver.file_name().to_string_lossy().to_string();
                    let bin = ver.path().join("bin").join("Hostx64").join("x64").join(tool);
                    let inc = ver.path().join("include");
                    if bin.is_file() {
                        if best.as_ref().map_or(true, |(b, _, _)| ver_name > *b) {
                            best = Some((ver_name, bin, inc));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, bin, inc)| (bin, Some(inc)))
}

fn main() {
    println!("cargo:rerun-if-changed=src/seh_scan.c");
    println!("cargo:rustc-check-cfg=cfg(has_seh_scan)");
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let obj_path = out_dir.join("seh_scan.obj");
    let lib_path = out_dir.join("seh_scan.lib");

    let (cl_exe, msvc_inc) = find_msvc_tool("cl.exe").expect("MSVC cl.exe not found");
    let (lib_exe, _) = find_msvc_tool("lib.exe").expect("MSVC lib.exe not found");

    let mut cmd = Command::new(&cl_exe);
    cmd.args(["/nologo", "/c", "/O2", "/MT", "/GS-"]);
    if let Some(inc) = msvc_inc {
        cmd.arg(format!("/I{}", inc.display()));
    }
    // Also add Windows UCRT include dir if present (for stdint.h / stddef.h)
    let kits_inc = Path::new(r"C:\Program Files (x86)\Windows Kits\10\Include");
    if let Ok(vers) = std::fs::read_dir(kits_inc) {
        let mut kit_vers: Vec<PathBuf> = vers.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        kit_vers.sort();
        if let Some(latest) = kit_vers.last() {
            let ucrt = latest.join("ucrt");
            if ucrt.is_dir() {
                cmd.arg(format!("/I{}", ucrt.display()));
            }
        }
    }
    cmd.arg(format!("/Fo{}", obj_path.display()));
    cmd.arg("src/seh_scan.c");

    let out = cmd.output().expect("failed to execute cl.exe");
    if !out.status.success() {
        panic!(
            "cl.exe failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let lib_out = Command::new(&lib_exe)
        .args(["/nologo", &format!("/OUT:{}", lib_path.display())])
        .arg(&obj_path)
        .output()
        .expect("failed to execute lib.exe");
    if !lib_out.status.success() {
        panic!(
            "lib.exe failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&lib_out.stdout),
            String::from_utf8_lossy(&lib_out.stderr)
        );
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=seh_scan");
    println!("cargo:rustc-cfg=has_seh_scan");
    println!("cargo:rustc-check-cfg=cfg(has_seh_scan)");
}
