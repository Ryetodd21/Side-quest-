#!/bin/sh
# Build APK Muse N One wgpu/winit: cargo cdylib (android_main
# NativeActivity) + MainActivity Java tipis untuk immersive
# fullscreen + aapt2 + d8 + zipalign + apksigner.
# Package TETAP rust.pixel + signer yang sama supaya APK ini
# meng-upgrade instalasi lama dan save di
# /data/data/rust.pixel/files tetap terbaca.
# minSdk 24 (Vulkan Android mulai API 24; GLES fallback wgpu
# di .so yang sama). HP API 18-23 tidak bisa install lagi.
# Butuh: JAVA_HOME (JDK 17), ANDROID_HOME (SDK platform 37.1 +
# build-tools 37; override BUILD_TOOLS/ANDROID_PLATFORM),
# NDK_HOME (NDK r30), target aarch64-linux-android.
set -eu
cd "$(dirname "$0")/.."
: "${JAVA_HOME:?set JAVA_HOME ke JDK 17}"
: "${ANDROID_HOME:?set ANDROID_HOME ke Android SDK}"
: "${NDK_HOME:?set NDK_HOME ke Android NDK}"
export PATH="$JAVA_HOME/bin:$PATH"
BT="$ANDROID_HOME/build-tools/${BUILD_TOOLS:-37.0.0}"
AJAR="$ANDROID_HOME/platforms/${ANDROID_PLATFORM:-android-37.1}/android.jar"
NDKBIN="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
# versionCode dari versi yang sama: 0.5.1 -> 501, naik tiap rilis
VCODE=$(echo "$VER" | awk -F. '{printf "%d", $1*10000+$2*100+$3}')
OUT=target/manual-apk
rm -rf "$OUT"; mkdir -p "$OUT/obj" "$OUT/apk/lib/arm64-v8a"

# 1. .so Rust wgpu/winit (android_main diekspor src/main.rs)
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDKBIN/aarch64-linux-android24-clang"
export CC_aarch64_linux_android="$NDKBIN/aarch64-linux-android24-clang"
export CXX_aarch64_linux_android="$NDKBIN/aarch64-linux-android24-clang++"
export AR_aarch64_linux_android="$NDKBIN/llvm-ar"
export ANDROID_NDK_ROOT="$NDK_HOME"
# Audio Android FFI Rust (AAudio/OpenSL ES), tanpa cpal/Oboe/
# C++ runtime.
cargo build --release --locked --lib --target aarch64-linux-android
# Gerbang linkage: simbol C++ ABI undefined (selain
# __cxa_atexit/__cxa_finalize dari libc) = build GAGAL,
# jangan sampai APK crash dlopen terkirim lagi.
UNDEF=$("$NDKBIN/llvm-nm" -D --undefined-only \
    target/aarch64-linux-android/release/libpixel.so \
    | grep -E '__cxa_|__gxx|_Z' \
    | grep -vE '__cxa_atexit|__cxa_finalize' || true)
if [ -n "$UNDEF" ]; then
    echo "GAGAL: simbol C++ undefined tanpa provider:" >&2
    echo "$UNDEF" >&2
    exit 1
fi
cp target/aarch64-linux-android/release/libpixel.so "$OUT/apk/lib/arm64-v8a/"

# 2. Manifest: package/label/landscape/cutout sama seperti
#    lama; activity NativeActivity subclass + minSdk 24.
cat > "$OUT/AndroidManifest.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
        package="rust.pixel"
        android:versionCode="$VCODE"
        android:versionName="$VER">
    <uses-sdk android:targetSdkVersion="29" android:minSdkVersion="24" />
    <uses-feature android:name="android.hardware.vulkan.version" android:version="4194304" android:required="false" />
    <uses-feature android:glEsVersion="0x00030000" android:required="false" />
    <application android:hasCode="true" android:label="Muse N One"
            android:extractNativeLibs="true"
            android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
        <activity
                android:name=".MainActivity"
                android:label="Muse N One"
                android:configChanges="orientation|keyboardHidden|screenSize|smallestScreenSize|screenLayout|density|fontScale|uiMode|keyboard|navigation|locale|layoutDirection|colorMode|touchscreen|mcc|mnc"
                android:exported="true"
                android:launchMode="singleTask"
                android:screenOrientation="userLandscape"
                android:windowLayoutInDisplayCutoutMode="shortEdges">
            <meta-data android:name="android.app.lib_name" android:value="pixel" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
EOF
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJAR" --manifest "$OUT/AndroidManifest.xml"

# 3. Java MainActivity (immersive) -> dex
"$JAVA_HOME/bin/javac" -source 8 -target 8 -cp "$AJAR" -d "$OUT/obj" \
    tools/android/MainActivity.java
find "$OUT/obj" -name '*.class' -print0 | xargs -0 \
    "$BT/d8" --min-api 24 --lib "$AJAR" --output "$OUT/apk"

# 4. Gabung + align + sign (debug keystore sama seperti sebelumnya)
(cd "$OUT/apk" && unzip -o -q ../base.apk AndroidManifest.xml resources.arsc 2>/dev/null \
    || unzip -o -q ../base.apk AndroidManifest.xml)
(cd "$OUT/apk" && zip -q -r ../unsigned.apk . -x 'lib/*' && zip -q -r ../unsigned.apk lib)
"$BT/zipalign" -f -P 16 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
# signing debug untuk build pribadi; rilis isi KEYSTORE +
# KEYSTORE_PASS eksplisit (jangan andalkan default debug)
KS="${KEYSTORE:-${DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}}"
# Password lewat env, bukan argv (argv terlihat di ps).
export APKSIGNER_KS_PASS="${KEYSTORE_PASS:-android}"
export APKSIGNER_KEY_PASS="${KEY_PASS:-$APKSIGNER_KS_PASS}"
"$BT/apksigner" sign --ks "$KS" --ks-pass env:APKSIGNER_KS_PASS \
    --key-pass env:APKSIGNER_KEY_PASS \
    --out "$OUT/pixel.apk" "$OUT/aligned.apk"
"$BT/zipalign" -c -P 16 4 "$OUT/pixel.apk"
echo "APK: $OUT/pixel.apk ($(stat -c%s "$OUT/pixel.apk") byte, versionName $VER code $VCODE, minSdk 24)"
