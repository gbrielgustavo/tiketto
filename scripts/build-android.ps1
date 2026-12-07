$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot

# Locate Android SDK
if (-not $env:ANDROID_HOME) {
    $defaultSdk = Join-Path $env:LOCALAPPDATA "Android\Sdk"
    if (Test-Path $defaultSdk) { $env:ANDROID_HOME = $defaultSdk }
    else { throw "ANDROID_HOME is not set and default SDK was not found." }
}

# Locate latest installed NDK
$ndkRoot = Join-Path $env:ANDROID_HOME "ndk"
$ndkVer = Get-ChildItem $ndkRoot -Directory | Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty Name
if (-not $ndkVer) { throw "No NDK found under $ndkRoot. Install 'NDK (Side by side)' in Android Studio." }
$ndkBin = Join-Path $ndkRoot "$ndkVer\toolchains\llvm\prebuilt\windows-x86_64\bin"

# Locate JDK 17/21 if JAVA_HOME is missing or too new for Gradle 8.7
if (-not $env:JAVA_HOME) {
    $jbr21 = Join-Path $env:USERPROFILE ".jdks\jbr-21.0.11"
    if (Test-Path $jbr21) { $env:JAVA_HOME = $jbr21 }
}

Push-Location $Root
try {
    Write-Host "Ensuring aarch64-linux-android Rust target..." -ForegroundColor Cyan
    rustup +stable-x86_64-pc-windows-msvc target add aarch64-linux-android | Out-Null

    $env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $ndkBin "aarch64-linux-android26-clang.cmd"
    $env:CC_aarch64_linux_android = Join-Path $ndkBin "aarch64-linux-android26-clang.cmd"
    $env:AR_aarch64_linux_android = Join-Path $ndkBin "llvm-ar.exe"

    Write-Host "Compiling libpomodoro_android.so (arm64-v8a)..." -ForegroundColor Cyan
    cargo +stable-x86_64-pc-windows-msvc build --release -p pomodoro-android --target aarch64-linux-android

    $jniDir = Join-Path $Root "android\app\src\main\jniLibs\arm64-v8a"
    New-Item -ItemType Directory -Force -Path $jniDir | Out-Null
    Copy-Item (Join-Path $Root "target\aarch64-linux-android\release\libpomodoro_android.so") (Join-Path $jniDir "libpomodoro_android.so") -Force

    # Avoid OneDrive file-locking during Gradle incremental builds
    $env:USE_TEMP_BUILD_DIR = "1"
    $gradleBat = Get-ChildItem "$env:USERPROFILE\.gradle\wrapper\dists\gradle-8.7-bin" -Recurse -Filter "gradle.bat" | Select-Object -First 1 -ExpandProperty FullName
    if (-not $gradleBat) { throw "Gradle 8.7 not found. Open the android/ folder in Android Studio or install Gradle." }

    Write-Host "Building Android APK (release)..." -ForegroundColor Cyan
    Push-Location (Join-Path $Root "android")
    try {
        & $gradleBat assembleRelease --no-daemon
    } finally {
        Pop-Location
    }

    $apkSrc = Join-Path $env:TEMP "pomodoro-android-build\app\outputs\apk\release\app-release.apk"
    $apkDst = Join-Path $Root "android\app\build\outputs\apk\release\app-release.apk"
    New-Item -ItemType Directory -Force -Path (Split-Path $apkDst) | Out-Null
    Copy-Item $apkSrc $apkDst -Force

    Write-Host "Done! APK: $apkDst" -ForegroundColor Green
} finally {
    Pop-Location
}
