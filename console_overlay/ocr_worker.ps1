# GTA VI Türkçe Yama — Konsol Ekran Yakalama OCR İşçisi (Windows WinRT)
# Sıfır harici bağımlılık: yerleşik Windows.Media.Ocr + System.Drawing kullanır.
$ErrorActionPreference = "Stop"

[Console]::InputEncoding  = New-Object System.Text.UTF8Encoding($false)
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Runtime.WindowsRuntime

# DPI-aware koordinatlar (4K / %125 / %150 ölçeklemelerde kayma olmaması için)
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class Gta6TrDpi {
    [DllImport("user32.dll")]
    public static extern bool SetProcessDPIAware();
}
"@
[void][Gta6TrDpi]::SetProcessDPIAware()

# WinRT tiplerini yükle
[void][Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType = WindowsRuntime]
[void][Windows.Media.Ocr.OcrResult, Windows.Foundation, ContentType = WindowsRuntime]
[void][Windows.Graphics.Imaging.BitmapDecoder, Windows.Foundation, ContentType = WindowsRuntime]
[void][Windows.Graphics.Imaging.SoftwareBitmap, Windows.Foundation, ContentType = WindowsRuntime]
[void][Windows.Globalization.Language, Windows.Foundation, ContentType = WindowsRuntime]

$script:AsTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]

function Await-WinRtOp($winRtOp, [type]$resultType) {
    $netTask = $script:AsTaskGeneric.MakeGenericMethod($resultType).Invoke($null, @($winRtOp))
    [void]$netTask.Wait(-1)
    return $netTask.Result
}

function Write-JsonLine($obj) {
    $json = $obj | ConvertTo-Json -Compress -Depth 6
    [Console]::Out.WriteLine($json)
    [Console]::Out.Flush()
}

function Get-FrameSignature([System.Drawing.Bitmap]$bmp) {
    # 32x8 küçük gri tonlamalı imza (~0.2 ms) — altyazı değişmediyse OCR atlanır
    $sig = New-Object byte[] 256
    $small = New-Object System.Drawing.Bitmap(32, 8)
    try {
        $g = [System.Drawing.Graphics]::FromImage($small)
        try {
            $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::Bilinear
            $g.DrawImage($bmp, 0, 0, 32, 8)
        } finally {
            $g.Dispose()
        }
        $idx = 0
        for ($y = 0; $y -lt 8; $y++) {
            for ($x = 0; $x -lt 32; $x++) {
                $c = $small.GetPixel($x, $y)
                $sig[$idx] = [byte](([int]$c.R * 30 + [int]$c.G * 59 + [int]$c.B * 11) / 100)
                $idx++
            }
        }
    } finally {
        $small.Dispose()
    }
    return $sig
}

function Get-SignatureDiff([byte[]]$a, [byte[]]$b) {
    if ($null -eq $a -or $null -eq $b -or $a.Length -ne $b.Length) { return 255.0 }
    $sum = 0
    for ($i = 0; $i -lt $a.Length; $i++) {
        $d = [int]$a[$i] - [int]$b[$i]
        if ($d -lt 0) { $d = -$d }
        $sum += $d
    }
    return $sum / [double]$a.Length
}

function Recognize-Bitmap([Windows.Media.Ocr.OcrEngine]$engine, [System.Drawing.Bitmap]$bmp, [int]$upscale) {
    $workBmp = $bmp
    $ownsWork = $false
    if ($upscale -gt 1 -and ($bmp.Width * $upscale) -le 3840 -and ($bmp.Height * $upscale) -le 2160) {
        $workBmp = New-Object System.Drawing.Bitmap(($bmp.Width * $upscale), ($bmp.Height * $upscale))
        $ownsWork = $true
        $g = [System.Drawing.Graphics]::FromImage($workBmp)
        try {
            $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $g.DrawImage($bmp, 0, 0, $workBmp.Width, $workBmp.Height)
        } finally {
            $g.Dispose()
        }
    }

    $ms = New-Object System.IO.MemoryStream
    $ras = $null
    try {
        $workBmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Bmp)
        $ms.Position = 0
        $ras = [System.IO.WindowsRuntimeStreamExtensions]::AsRandomAccessStream($ms)
        $decoder = Await-WinRtOp ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($ras)) ([Windows.Graphics.Imaging.BitmapDecoder])
        $softBmp = Await-WinRtOp ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
        try {
            $ocrRes = Await-WinRtOp ($engine.RecognizeAsync($softBmp)) ([Windows.Media.Ocr.OcrResult])
            $lines = @()
            foreach ($line in $ocrRes.Lines) {
                $t = $line.Text.Trim()
                if ($t.Length -gt 0) {
                    $lines += $t
                }
            }
            return ,$lines
        } finally {
            $softBmp.Dispose()
        }
    } finally {
        if ($null -ne $ras) { $ras.Dispose() }
        $ms.Dispose()
        if ($ownsWork) { $workBmp.Dispose() }
    }
}

$ocrEngine = $null
$ocrLang = ""
$prevSig = $null

while ($true) {
    $raw = [Console]::In.ReadLine()
    if ($null -eq $raw) { break }
    $raw = $raw.Trim()
    if ($raw.Length -eq 0) { continue }

    try {
        $req = $raw | ConvertFrom-Json
        $cmd = $req.cmd

        if ($cmd -eq "quit") {
            Write-JsonLine @{ ok = $true }
            break
        }
        elseif ($cmd -eq "init") {
            $wanted = if ($req.lang) { [string]$req.lang } else { "en-US" }
            $langObj = New-Object Windows.Globalization.Language($wanted)
            if ([Windows.Media.Ocr.OcrEngine]::IsLanguageSupported($langObj)) {
                $ocrEngine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage($langObj)
                $ocrLang = $wanted
            }
            if ($null -eq $ocrEngine) {
                $ocrEngine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
                if ($null -ne $ocrEngine) {
                    $ocrLang = $ocrEngine.RecognizerLanguage.LanguageTag
                }
            }
            if ($null -eq $ocrEngine) {
                Write-JsonLine @{ ok = $false; error = "Windows OCR dil paketi bulunamadi (en-US yukleyin)." }
            } else {
                Write-JsonLine @{ ok = $true; lang = $ocrLang }
            }
        }
        elseif ($cmd -eq "ocr_region") {
            if ($null -eq $ocrEngine) {
                Write-JsonLine @{ ok = $false; error = "OCR engine not initialized" }
                continue
            }
            $x = [int]$req.x
            $y = [int]$req.y
            $w = [Math]::Max(16, [int]$req.w)
            $h = [Math]::Max(16, [int]$req.h)
            $upscale = if ($req.upscale) { [int]$req.upscale } else { 2 }
            $force = [bool]$req.force
            $threshold = if ($null -ne $req.diff_threshold) { [double]$req.diff_threshold } else { 2.0 }

            $bmp = New-Object System.Drawing.Bitmap($w, $h, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
            try {
                $g = [System.Drawing.Graphics]::FromImage($bmp)
                try {
                    $g.CopyFromScreen($x, $y, 0, 0, (New-Object System.Drawing.Size($w, $h)))
                } finally {
                    $g.Dispose()
                }
                $sig = Get-FrameSignature $bmp
                $diff = Get-SignatureDiff $prevSig $sig
                if (-not $force -and $diff -lt $threshold) {
                    Write-JsonLine @{ ok = $true; changed = $false; diff = [Math]::Round($diff, 2) }
                    continue
                }
                $prevSig = $sig
                $lines = Recognize-Bitmap $ocrEngine $bmp $upscale
                Write-JsonLine @{ ok = $true; changed = $true; diff = [Math]::Round($diff, 2); lines = $lines }
            } finally {
                $bmp.Dispose()
            }
        }
        elseif ($cmd -eq "ocr_file") {
            if ($null -eq $ocrEngine) {
                Write-JsonLine @{ ok = $false; error = "OCR engine not initialized" }
                continue
            }
            $path = [string]$req.path
            $upscale = if ($req.upscale) { [int]$req.upscale } else { 2 }
            $bmp = New-Object System.Drawing.Bitmap($path)
            try {
                $lines = Recognize-Bitmap $ocrEngine $bmp $upscale
                Write-JsonLine @{ ok = $true; changed = $true; lines = $lines }
            } finally {
                $bmp.Dispose()
            }
        }
        elseif ($cmd -eq "reset_diff") {
            $prevSig = $null
            Write-JsonLine @{ ok = $true }
        }
        else {
            Write-JsonLine @{ ok = $false; error = "Unknown cmd: $cmd" }
        }
    } catch {
        Write-JsonLine @{ ok = $false; error = $_.Exception.Message }
    }
}
