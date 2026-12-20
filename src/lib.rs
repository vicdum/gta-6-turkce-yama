//! GTA VI Turkish Localization Loader v3.7.0
//! -----------------------------------------
//! Universal runtime PRD0 text localization mod:
//! - Windows: native `.dll` / `.asi` loader (`src/win.rs`) for VODKA, LARP / LarpCity,
//!   VIctory, and ViceHook. Zero external crates, static MSVC CRT (`+crt-static`).
//! - Linux: native PengVIn ABI v1 `.so` mod (`src/pengvin.rs`) for PengVIn. Zero external
//!   crates, PengVIn guarded memory + `/proc/self/maps` instant scanner.

#![allow(non_snake_case, non_camel_case_types)]

mod tr;

#[cfg(target_os = "windows")]
mod win;

#[cfg(target_os = "linux")]
mod pengvin;
