# Neuronify Android wrapper

The GitHub Actions workflow builds the existing Rust/WebAssembly app with the repository's official Trunk build action, then packages the generated `dist` directory with Capacitor for Android.

Push to `main` or run **Actions → Build Android APK → Run workflow**. Download the `neuronify-android-debug-apk` artifact and install `app-debug.apk`.
