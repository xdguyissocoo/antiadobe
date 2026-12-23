#!/data/user/0/ai.antigem/files/usr/bin/bash
# Build AntiAdobe.apk: Rust cdylib core + Java Android UI (aapt2 + javac + d8 + apksigner)
set -euo pipefail
cd "$(dirname "$0")"

ANDROID_JAR="${ANDROID_JAR:-/data/user/0/ai.antigem/files/usr/tmp/android-33.jar}"
AAPT2="${AAPT2:-aapt2}"
D8="${D8:-d8}"
APKSIGNER="${APKSIGNER:-apksigner}"
JAVAC="${JAVAC:-javac}"
KEYTOOL="${KEYTOOL:-keytool}"
TARGET="${TARGET:-aarch64-linux-android}"
OUT="${OUT:-../AntiAdobe.apk}"
KEYSTORE="${KEYSTORE:-keystore/debug.keystore}"

for tool in "$AAPT2" "$D8" "$APKSIGNER" "$JAVAC" "$KEYTOOL"; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: '$tool' not found" >&2; exit 1; }
done
[ -f "$ANDROID_JAR" ] || { echo "ERROR: android.jar not found at $ANDROID_JAR" >&2; exit 1; }

echo "==> Building Rust core ($TARGET)"
cargo build --target "$TARGET" --release
SO="target/$TARGET/release/libantiadobe_core.so"
[ -f "$SO" ] || { echo "ERROR: $SO missing" >&2; exit 1; }

BUILD=build
APP=app/src/main
rm -rf "$BUILD"
mkdir -p "$BUILD/gen" "$BUILD/classes" "$BUILD/apk" "$BUILD/native/lib/arm64-v8a"

echo "==> Compile resources"
"$AAPT2" compile --dir "$APP/res" -o "$BUILD/res.zip"

echo "==> Link resources"
"$AAPT2" link -I "$ANDROID_JAR" \
  --manifest "$APP/AndroidManifest.xml" \
  --java "$BUILD/gen" \
  --min-sdk-version 26 \
  --target-sdk-version 33 \
  -o "$BUILD/apk/base.apk" \
  "$BUILD/res.zip"

echo "==> Compile Java"
find "$BUILD/gen" "$APP/java" -name '*.java' > "$BUILD/sources.txt"
"$JAVAC" -source 1.8 -target 1.8 -nowarn \
  -classpath "$ANDROID_JAR" \
  -d "$BUILD/classes" \
  @"$BUILD/sources.txt"

echo "==> Dex"
find "$BUILD/classes" -name '*.class' > "$BUILD/classes.txt"
"$D8" --lib "$ANDROID_JAR" --min-api 26 --output "$BUILD/apk" @"$BUILD/classes.txt"

echo "==> Package"
cp "$BUILD/apk/base.apk" "$BUILD/apk/unsigned.apk"
( cd "$BUILD/apk" && zip -q -u unsigned.apk classes.dex )
cp "$SO" "$BUILD/native/lib/arm64-v8a/libantiadobe_core.so"
( cd "$BUILD/native" && zip -q -0 -u "$OLDPWD/$BUILD/apk/unsigned.apk" lib/arm64-v8a/libantiadobe_core.so )

echo "==> Sign"
mkdir -p "$(dirname "$KEYSTORE")"
if [ ! -f "$KEYSTORE" ]; then
  "$KEYTOOL" -genkeypair \
    -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=AntiAdobe, OU=Dev, O=Antigem, L=NA, S=NA, C=US" 2>/dev/null
fi

"$APKSIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android \
  --out "$OUT" "$BUILD/apk/unsigned.apk"
rm -f "$OUT.idsig"

echo "==> Done: $(cd "$(dirname "$OUT")" && pwd)/$(basename "$OUT")"
ls -lh "$OUT"