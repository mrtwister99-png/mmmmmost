# Sestaví nativní knihovnu a debug APK.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

Set-Location $root
cargo ndk -t x86_64 -t arm64-v8a --platform 26 -o android/app/src/main/jniLibs build --release -p venek-android
if ($LASTEXITCODE) { exit $LASTEXITCODE }

Set-Location "$root/android"
./gradlew.bat assembleDebug --console=plain
exit $LASTEXITCODE
