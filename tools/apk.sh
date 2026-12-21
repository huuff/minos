#!/bin/sh
# Builds the release APK. Run through `just apk`, which provides the Android SDK.
set -eu

if [ -z "${CARGO_APK_RELEASE_KEYSTORE:-}" ]; then
    # No key of your own: sign with Android's debug key, making one if needed.
    export CARGO_APK_RELEASE_KEYSTORE="$HOME/.android/debug.keystore"
    export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
    if [ ! -f "$CARGO_APK_RELEASE_KEYSTORE" ]; then
        mkdir -p "$HOME/.android"
        keytool -genkey -v -keystore "$CARGO_APK_RELEASE_KEYSTORE" -storepass android \
            -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 \
            -dname "CN=Android Debug,O=Android,C=US"
    fi
fi

cargo apk build --lib --release
