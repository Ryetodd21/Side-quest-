#!/bin/sh
# Build APK Muse N One tanpa cargo-quad-apk (parser Cargo-nya menolak
# edition 2024 + lockfile v4). Jalur resmi Android: cargo cdylib +
# javac MainActivity miniquad + aapt2 + d8 + zipalign + apksigner.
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
# versionCode dari versi yang sama: 0.5.0 -> 500, naik tiap rilis
VCODE=$(echo "$VER" | awk -F. '{printf "%d", $1*10000+$2*100+$3}')
OUT=target/manual-apk
rm -rf "$OUT"; mkdir -p "$OUT/res/layout" "$OUT/gen" "$OUT/obj" "$OUT/apk/lib/arm64-v8a"

# 1. .so Rust (edition 2024, quad_main diekspor src/main.rs)
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDKBIN/aarch64-linux-android21-clang"
export CC_aarch64_linux_android="$NDKBIN/aarch64-linux-android21-clang"
export CXX_aarch64_linux_android="$NDKBIN/aarch64-linux-android21-clang++"
export AR_aarch64_linux_android="$NDKBIN/llvm-ar"
cargo build --release --offline --lib --target aarch64-linux-android
cp target/aarch64-linux-android/release/libpixel.so "$OUT/apk/lib/arm64-v8a/"

# 2. Manifest + layout (sama persis keluaran cargo-quad-apk lama)
cat > "$OUT/AndroidManifest.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
        package="rust.pixel"
        android:versionCode="$VCODE"
        android:versionName="$VER">
    <uses-sdk android:targetSdkVersion="29" android:minSdkVersion="18" />
    <uses-feature android:glEsVersion="0x00020000" android:required="true"></uses-feature>
    <application android:hasCode="true" android:label="Muse N One"
            android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
        <activity
                android:name=".MainActivity"
                android:label="Muse N One"
                android:configChanges="orientation|keyboardHidden|screenSize"
                android:exported="true"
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
cat > "$OUT/res/layout/main.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<LinearLayout xmlns:android="http://schemas.android.com/apk/res/android"
    android:orientation="vertical"
    android:layout_width="fill_parent"
    android:layout_height="fill_parent">
</LinearLayout>
EOF
"$BT/aapt2" compile --dir "$OUT/res" -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/base.apk" -I "$AJAR" --manifest "$OUT/AndroidManifest.xml" \
    --java "$OUT/gen" "$OUT/res.zip"

# 3. Java miniquad (patch lokal) -> dex
mkdir -p "$OUT/java/rust/pixel" "$OUT/java/quad_native"
sed 's/TARGET_PACKAGE_NAME/rust.pixel/; s/LIBRARY_NAME/pixel/' \
    patches/miniquad/java/MainActivity.java > "$OUT/java/rust/pixel/MainActivity.java"
cp patches/miniquad/java/QuadNative.java "$OUT/java/quad_native/"
"$JAVA_HOME/bin/javac" -source 8 -target 8 -cp "$AJAR" -d "$OUT/obj" \
    "$OUT/gen/rust/pixel/R.java" \
    "$OUT/java/rust/pixel/MainActivity.java" \
    "$OUT/java/quad_native/QuadNative.java"
find "$OUT/obj" -name '*.class' -print0 | xargs -0 \
    "$BT/d8" --min-api 18 --lib "$AJAR" --output "$OUT/apk"

# 4. Gabung + align + sign (debug keystore sama seperti sebelumnya)
cd "$OUT/apk" && unzip -o -q ../base.apk AndroidManifest.xml resources.arsc 'res/*' && cd - >/dev/null
(cd "$OUT/apk" && zip -q -r ../unsigned.apk .)
"$BT/zipalign" -f 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
# signing debug untuk build pribadi; rilis isi KEYSTORE +
# KEYSTORE_PASS eksplisit (jangan andalkan default debug)
KS="${KEYSTORE:-${DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}}"
KSP="${KEYSTORE_PASS:-android}"
"$BT/apksigner" sign --ks "$KS" --ks-pass "pass:$KSP" --key-pass "pass:$KSP" \
    --out "$OUT/pixel.apk" "$OUT/aligned.apk"
echo "APK: $OUT/pixel.apk ($(stat -c%s "$OUT/pixel.apk") byte, versionName $VER code $VCODE)"
