# Run after cargo build --release --locked, from the repository root.
param([switch]$English, [string]$WixBin = "$PSScriptRoot\..\.tools\wix")
$ErrorActionPreference = 'Stop'
$build = (New-Item -ItemType Directory -Path 'dist\msi' -Force).FullName
$version = (Select-String '^version = "([0-9.]+)"' Cargo.toml).Matches[0].Groups[1].Value
if (!$version) { throw 'Package version missing' }
$rtf = '{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs19 ' + ((Get-Content LICENSE) -join '\par ') + '}'
Set-Content -Encoding Ascii -LiteralPath "$build\license.rtf" -Value $rtf
$culture = if ($English) { 'en-us' } else { 'zh-cn' }
$suffix = if ($English) { '-en' } else { '' }
$defines = @()
if ($English) { $defines += '-dEnglish=1' }
& "$WixBin\candle.exe" @defines -nologo -arch x64 "-dVersion=$version" "-dBuildDir=$build" -out "$build\windows.wixobj" tools\windows.wxs
if ($LASTEXITCODE) { throw 'WiX compilation failed' }
& "$WixBin\light.exe" -nologo -ext WixUIExtension "-cultures:$culture" -out "dist\LumaWall-$version-windows-x64$suffix.msi" "$build\windows.wixobj"
if ($LASTEXITCODE) { throw 'WiX linking failed' }
