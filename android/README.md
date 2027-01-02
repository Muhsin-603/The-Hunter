# The Hunter — Android APK Wrapper

Minimal Kotlin `WebView` wrapper (`com.muhsin603.thehunter`) that keeps 100% of the game in Rust/WASM.

## How Updating Works
- **Normal game/WASM/web updates (automatic & silent):** The app loads `https://muhsin-603.github.io/The-Hunter/` directly using the network-first `web/sw.js`. When you push to `main` and GitHub Pages deploys, players receive the update automatically on next launch with **no APK rebuild required**.
- **First-launch offline fallback:** A local copy of `web/` is copied into `app/src/main/assets/web/` at build time and served via `WebViewAssetLoader` if the device is offline before its first online load.
- **Native shell updates only:** On launch, the app checks `https://muhsin-603.github.io/The-Hunter/shell-version.json`. It only prompts **Update APK** (opening the latest GitHub Release) when `minShellVersion` is higher than `BuildConfig.SHELL_VERSION` in `app/build.gradle.kts`.

## Prerequisites (Local Windows Build)
- Android Studio (or Android SDK + JDK 17 + Gradle)
- Copy `web/*` into `android/app/src/main/assets/web/` before assembling

## Adding to `build-all.bat`
Add this block at the end of your local `build-all.bat` (after `web\the_hunter.wasm` is copied):

```bat
REM --- Android APK Wrapper (optional; requires Android SDK + Gradle / Android Studio) ---
if exist android\gradlew.bat (
    if exist android\app\src\main\assets\web rmdir /s /q android\app\src\main\assets\web
    mkdir android\app\src\main\assets\web
    xcopy /e /i /y web android\app\src\main\assets\web >nul
    pushd android
    call gradlew.bat assembleDebug
    popd
    if exist android\app\build\outputs\apk\debug\app-debug.apk (
        copy /y android\app\build\outputs\apk\debug\app-debug.apk standalone\the-hunter.apk >nul
    )
)
```

*(Or open `android/` in Android Studio once to generate the Gradle wrapper `gradlew.bat` and build a signed release APK via **Build → Generate Signed Bundle / APK**.)*
