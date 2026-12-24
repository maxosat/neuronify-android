# Neuronify for Android

This folder adds an Android APK build around Neuronify's existing WebAssembly app.
The simulator itself is built from the repository's `neuronify/` Rust crate and
runs locally inside Android System WebView (no remote server is required).

## Build on GitHub Actions

1. Push this repository to GitHub.
2. Open **Actions → Build Android APK → Run workflow**.
3. Download the `neuronify-android-debug-apk` artifact and install
   `app-debug.apk` on the phone.

The workflow builds the WebAssembly app with Trunk, generates the Capacitor
Android project, and builds a debug APK. It does not require committing generated
Gradle files or signing credentials.

## Local build prerequisites

Rust stable with `wasm32-unknown-unknown`, Trunk 0.21.14, Node.js 22,
JDK 21, Android SDK (API 35+), and Gradle/Android build tools.

From the repository root:

```sh
cd neuronify
trunk build --release --features vetted-examples --public-url ./ --dist ../android-wrapper/www
cd ../android-wrapper
npm install
npx cap add android
npx cap sync android
cd android
./gradlew assembleDebug
```

APK output: `android/app/build/outputs/apk/debug/app-debug.apk`.

## Notes

- This is a WebView-based Android package, not a native Rust/wgpu Android renderer.
- Rendering uses the existing WebAssembly/WebGL build. Android System WebView must
  support WebGL2.
- First launch and simulation performance depend on the phone's WebView/GPU.
