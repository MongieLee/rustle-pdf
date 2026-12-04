# 打包 Windows 便携版：生成 dist\Rustle\（可选 -Zip 同时生成压缩包）
#
# 用法：
#   .\scripts\bundle-windows.ps1        # 只生成 dist\Rustle
#   .\scripts\bundle-windows.ps1 -Zip   # 同时生成 dist\Rustle-<版本>-win-<架构>.zip
param(
    [switch]$Zip
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$AppName = "Rustle"
$BinName = "rustle-pdf"
$VersionLine = Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $VersionLine) {
    throw "无法从 Cargo.toml 读取版本号"
}
$Version = $VersionLine.Matches[0].Groups[1].Value
$Arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString().ToLowerInvariant()

$OutDir = "dist"
$AppDir = Join-Path $OutDir $AppName

# 1. pdfium 动态库
if (-not (Test-Path "lib\pdfium.dll")) {
    Write-Host "==> 未找到 lib\pdfium.dll，先下载"
    & (Join-Path $PSScriptRoot "get-pdfium.ps1")
}

# 2. 编译
Write-Host "==> cargo build --release"
cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "cargo build --release 失败（退出码 $LASTEXITCODE）"
}

# 3. 组装便携目录
Write-Host "==> 组装 $AppDir"
if (Test-Path $AppDir) {
    Remove-Item $AppDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $AppDir | Out-Null

Copy-Item "target/release/$BinName.exe" (Join-Path $AppDir "$AppName.exe") -Force
Copy-Item "lib\pdfium.dll" (Join-Path $AppDir "pdfium.dll") -Force
if (Test-Path "LICENSE") {
    Copy-Item "LICENSE" (Join-Path $AppDir "LICENSE") -Force
}

Write-Host "==> 完成：$AppDir"

# 4. 可选：打 zip 包
if ($Zip) {
    $ZipPath = Join-Path $OutDir "$AppName-$Version-win-$Arch.zip"
    if (Test-Path $ZipPath) {
        Remove-Item $ZipPath -Force
    }
    Write-Host "==> 打包 $ZipPath"
    Compress-Archive -Path $AppDir -DestinationPath $ZipPath
    Write-Host "==> 完成：$ZipPath"
}
