# Run after cargo build --release --locked, from the repository root.
param([string]$WixBin = "$PSScriptRoot\..\.tools\wix")
$ErrorActionPreference = 'Stop'
$build = (New-Item -ItemType Directory -Path 'dist\msi' -Force).FullName
$version = (Select-String '^version = "([0-9.]+)"' Cargo.toml).Matches[0].Groups[1].Value
if (!$version) { throw 'Package version missing' }
$rtf = '{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs19 ' + ((Get-Content LICENSE) -join '\par ') + '}'
Set-Content -Encoding Ascii -LiteralPath "$build\license.rtf" -Value $rtf
& "$WixBin\candle.exe" -nologo -arch x64 "-dVersion=$version" "-dBuildDir=$build" -out "$build\windows.wixobj" tools\windows.wxs
if ($LASTEXITCODE) { throw 'WiX compilation failed' }
& "$WixBin\light.exe" -nologo -ext WixUIExtension -cultures:zh-cn -out "dist\LumaWall-$version-windows-x64.msi" "$build\windows.wixobj"
if ($LASTEXITCODE) { throw 'WiX linking failed' }
