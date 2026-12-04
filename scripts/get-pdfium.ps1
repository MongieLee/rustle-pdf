# 下载 Windows 版 pdfium 动态库到项目根目录的 lib\ 下
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$Arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString().ToLowerInvariant()
switch ($Arch) {
    "x64"   { $Pkg = "pdfium-win-x64" }
    "arm64" { $Pkg = "pdfium-win-arm64" }
    default {
        Write-Error "不支持的架构: $Arch"
        exit 1
    }
}

$Tmp = Join-Path $env:TEMP ("pdfium-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $Tmp | Out-Null

try {
    $Archive = Join-Path $Tmp "pdfium.tgz"
    Write-Host "下载 $Pkg ..."
    curl.exe -fL "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/$Pkg.tgz" -o $Archive
    if ($LASTEXITCODE -ne 0) {
        throw "下载 $Pkg 失败（退出码 $LASTEXITCODE）"
    }

    tar.exe -xzf $Archive -C $Tmp bin/pdfium.dll
    if ($LASTEXITCODE -ne 0) {
        throw "解压 pdfium.dll 失败（退出码 $LASTEXITCODE）"
    }

    New-Item -ItemType Directory -Force -Path "lib" | Out-Null
    Copy-Item (Join-Path $Tmp "bin\pdfium.dll") "lib\pdfium.dll" -Force
    Write-Host "已安装: lib\pdfium.dll"
} finally {
    Remove-Item $Tmp -Recurse -Force -ErrorAction SilentlyContinue
}
