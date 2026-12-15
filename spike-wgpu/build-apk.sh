#!/bin/sh
# APK shell wgpu/winit terpisah — TIDAK menyentuh pixel.apk utama.
# NativeActivity (android-activity/winit), tanpa Java, arm64 saja
# (lib/arm64-v8a; belum terverifikasi di HP). minSdk 24:
# Vulkan Android mulai API 24; GLES fallback wgpu di dalam .so yang sama.
set -eu
cd "$(dirname "$0")"; SPIKE=$(pwd)
: "${JAVA_HOME:?set JAVA_HOME}"; : "${ANDROID_HOME:?set ANDROID_HOME}"; : "${NDK_HOME:?set NDK_HOME}"; export PATH="$JAVA_HOME/bin:$PATH"
BT="$ANDROID_HOME/build-tools/${BUILD_TOOLS:-37.0.0}"
AJAR="$ANDROID_HOME/platforms/${ANDROID_PLATFORM:-android-37.1}/android.jar"
NDKBIN="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDKBIN/aarch64-linux-android24-clang"
export CC_aarch64_linux_android="$NDKBIN/aarch64-linux-android24-clang"
export CXX_aarch64_linux_android="$NDKBIN/aarch64-linux-android24-clang++"
export AR_aarch64_linux_android="$NDKBIN/llvm-ar"
export ANDROID_NDK_ROOT="$NDK_HOME"
# Jalankan cargo dari /tmp: .cargo/config.toml proyek utama (vendor
# macroquad) tidak boleh ikut; shell mengambil crate dari jaringan.
# ANDROID_NDK_ROOT dibutuhkan oboe-sys (audio cpal Android).
(cd /tmp && cargo build --release --lib --target aarch64-linux-android \
  --manifest-path "$SPIKE/Cargo.toml")
OUT=target/shell-apk; rm -rf "$OUT"; mkdir -p "$OUT/apk/lib/arm64-v8a"
cp target/aarch64-linux-android/release/libspike_wgpu.so "$OUT/apk/lib/arm64-v8a/"
cat > "$OUT/AndroidManifest.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
        package="rust.spike_wgpu" android:versionCode="1" android:versionName="0.1.0">
    <uses-sdk android:targetSdkVersion="29" android:minSdkVersion="24" />
    <uses-feature android:name="android.hardware.vulkan.version" android:version="4194304" android:required="false" />
    <uses-feature android:glEsVersion="0x00030000" android:required="false" />
    <application android:hasCode="false" android:label="Muse N One wgpu shell"
            android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
        <activity android:name="android.app.NativeActivity"
                android:label="Muse N One wgpu shell"
                android:configChanges="orientation|keyboardHidden|screenSize"
                android:exported="true" android:screenOrientation="userLandscape">
            <meta-data android:name="android.app.lib_name" android:value="spike_wgpu" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
EOF
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJAR" --manifest "$OUT/AndroidManifest.xml"
(cd "$OUT/apk" && unzip -o -q ../base.apk AndroidManifest.xml resources.arsc 2>/dev/null || unzip -o -q ../base.apk AndroidManifest.xml)
(cd "$OUT/apk" && zip -q -r ../unsigned.apk .)
"$BT/zipalign" -f 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
KS="${KEYSTORE:-${DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}}"
# Password lewat env, bukan argv (argv terlihat di ps).
export APKSIGNER_KS_PASS="${KEYSTORE_PASS:-android}"
export APKSIGNER_KEY_PASS="${KEY_PASS:-$APKSIGNER_KS_PASS}"
"$BT/apksigner" sign --ks "$KS" --ks-pass env:APKSIGNER_KS_PASS \
    --key-pass env:APKSIGNER_KEY_PASS \
    --out "$OUT/muse-n-one-wgpu-shell.apk" "$OUT/aligned.apk"
echo "APK shell: $OUT/muse-n-one-wgpu-shell.apk ($(stat -c%s "$OUT/muse-n-one-wgpu-shell.apk") byte)"
