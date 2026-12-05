#!/usr/bin/env bash
# Bootstraps a fresh Linux cloud environment (Antigravity Remote Agents, GitHub Actions, etc.)
# with everything needed to port and verify dittomark's typed lint checks against Android lint 9.6:
#   - Rust toolchain (via rustup, if missing)
#   - Temurin JDK 21 (full JDK with jmods/java.base.jmod, if missing)
#   - Android SDK platform 35 (android.jar, data/api-versions.xml, data/annotations.zip)
#   - Android lint 9.6 (com.android.tools.lint:lint:32.6.0-alpha02) wrapper at $CLOUD_DIR/bin/lint96
#   - Pinned classpath jars for tools/ci/classpath.sh and tests/lint_types.rs
#   - $CLOUD_DIR/env.sh exporting LINT, ANDROID_HOME, JAVA_HOME, KOTLIN_STDLIB, COMPILE_SDK,
#     DITTOMARK_TEST_CLASSPATH, and DITTOMARK_TEST_LINT_CLASSPATH
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
cloud_dir=${DITTOMARK_CLOUD_DIR:-"$HOME/.cache/dittomark-cloud"}
compile_sdk=${COMPILE_SDK:-35}
lint_version=${LINT_VERSION:-32.6.0-alpha02}
cmdline_tools_url="https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip"
coursier_url="https://github.com/coursier/launchers/raw/master/coursier"

mkdir -p "$cloud_dir/bin" "$cloud_dir/libs"

say() { echo "setup-cloud.sh: $*" >&2; }

# 1. Rust toolchain
if ! command -v cargo >/dev/null 2>&1; then
  if [ -f "$HOME/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi
fi
if ! command -v cargo >/dev/null 2>&1; then
  say "installing Rust via rustup"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

# 2. Full JDK 21 (needs jmods/java.base.jmod)
find_jdk() {
  if [ -n "${JAVA_HOME:-}" ] && [ -f "$JAVA_HOME/jmods/java.base.jmod" ]; then
    echo "$JAVA_HOME"
    return 0
  fi
  if command -v java >/dev/null 2>&1; then
    local jh
    jh=$(java -XshowSettings:properties -version 2>&1 | sed -n 's/^ *java\.home = //p')
    if [ -n "$jh" ] && [ -f "$jh/jmods/java.base.jmod" ]; then
      echo "$jh"
      return 0
    fi
  fi
  if [ -f "$cloud_dir/jdk21/jmods/java.base.jmod" ]; then
    echo "$cloud_dir/jdk21"
    return 0
  fi
  return 1
}

if jdk_home=$(find_jdk); then
  say "using JDK at $jdk_home"
else
  arch=$(uname -m)
  case "$arch" in
    x86_64) adopt_arch=x64 ;;
    aarch64|arm64) adopt_arch=aarch64 ;;
    *) say "unsupported arch for auto-JDK install: $arch"; exit 1 ;;
  esac
  say "downloading Temurin JDK 21 ($adopt_arch)"
  tmp_tar="$cloud_dir/jdk21.tar.gz"
  curl --fail --silent --show-error --location --retry 3 \
    "https://api.adoptium.net/v3/binary/latest/21/ga/linux/${adopt_arch}/jdk/hotspot/normal/eclipse" \
    -o "$tmp_tar"
  rm -rf "$cloud_dir/jdk21" "$cloud_dir/jdk21.tmp"
  mkdir -p "$cloud_dir/jdk21.tmp"
  tar -xzf "$tmp_tar" -C "$cloud_dir/jdk21.tmp"
  mv "$cloud_dir/jdk21.tmp"/* "$cloud_dir/jdk21"
  rmdir "$cloud_dir/jdk21.tmp"
  rm -f "$tmp_tar"
  jdk_home="$cloud_dir/jdk21"
fi
export JAVA_HOME="$jdk_home"
export PATH="$JAVA_HOME/bin:$PATH"

# 3. Android SDK Platform $compile_sdk (android.jar + data/api-versions.xml + data/annotations.zip)
sdk_home=${ANDROID_HOME:-"$cloud_dir/android-sdk"}
if [ ! -f "$sdk_home/platforms/android-$compile_sdk/android.jar" ]; then
  sdk_home="$cloud_dir/android-sdk"
  mkdir -p "$sdk_home/cmdline-tools"
  if [ ! -x "$sdk_home/cmdline-tools/latest/bin/sdkmanager" ]; then
    say "downloading Android command-line tools"
    tmp_zip="$cloud_dir/cmdline-tools.zip"
    curl --fail --silent --show-error --location --retry 3 "$cmdline_tools_url" -o "$tmp_zip"
    rm -rf "$sdk_home/cmdline-tools/latest" "$sdk_home/cmdline-tools/tmp"
    mkdir -p "$sdk_home/cmdline-tools/tmp"
    unzip -q "$tmp_zip" -d "$sdk_home/cmdline-tools/tmp"
    mv "$sdk_home/cmdline-tools/tmp/cmdline-tools" "$sdk_home/cmdline-tools/latest"
    rmdir "$sdk_home/cmdline-tools/tmp"
    rm -f "$tmp_zip"
  fi
  say "installing Android SDK platform android-$compile_sdk"
  yes | "$sdk_home/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk_home" --licenses >/dev/null || true
  "$sdk_home/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk_home" "platforms;android-$compile_sdk"
fi
export ANDROID_HOME="$sdk_home"

# 4. Android lint 9.6 (com.android.tools.lint:lint:$lint_version) via coursier
lint_bin="$cloud_dir/bin/lint96"
lint_cp_file="$cloud_dir/lint-$lint_version.cp"
if [ ! -x "$lint_bin" ] || [ ! -s "$lint_cp_file" ]; then
  cs_jar="$cloud_dir/bin/coursier"
  if [ ! -f "$cs_jar" ]; then
    say "downloading coursier launcher"
    curl --fail --silent --show-error --location --retry 3 "$coursier_url" -o "$cs_jar"
    chmod +x "$cs_jar"
  fi
  say "resolving com.android.tools.lint:lint:$lint_version"
  "$JAVA_HOME/bin/java" -jar "$cs_jar" fetch \
    -r https://dl.google.com/dl/android/maven2 \
    -p "com.android.tools.lint:lint:$lint_version" > "$lint_cp_file"
  cat > "$lint_bin" <<EOF
#!/usr/bin/env bash
set -euo pipefail
cp_str=\$(cat "$lint_cp_file")
exec "\${JAVA_HOME:-$JAVA_HOME}/bin/java" -Xmx2g -cp "\$cp_str" com.android.tools.lint.Main "\$@"
EOF
  chmod +x "$lint_bin"
fi

# 5. Type-fixture classpath (kotlin-stdlib, java.base.jmod, kotlinx-coroutines)
say "preparing type-fixture classpath"
type_cp=$("$root/tools/ci/classpath.sh")
kotlin_stdlib="$root/target/ci-libs/kotlin-stdlib-2.4.21.jar"

# 6. Lint-types fixture jars (androidx.annotation, error_prone_annotations, jetbrains annotations)
fetch_jar() {
  local name=$1 url=$2
  local dest="$cloud_dir/libs/$name"
  if [ ! -f "$dest" ]; then
    say "downloading $name"
    curl --fail --silent --show-error --location --retry 3 "$url" -o "$dest.part"
    mv "$dest.part" "$dest"
  fi
  echo "$dest"
}

ann_jar=$(fetch_jar "annotation-jvm-1.9.1.jar" \
  "https://dl.google.com/dl/android/maven2/androidx/annotation/annotation-jvm/1.9.1/annotation-jvm-1.9.1.jar")
ep_jar=$(fetch_jar "error_prone_annotations-2.36.0.jar" \
  "https://repo.maven.apache.org/maven2/com/google/errorprone/error_prone_annotations/2.36.0/error_prone_annotations-2.36.0.jar")
jb_jar=$(fetch_jar "annotations-26.0.1.jar" \
  "https://repo.maven.apache.org/maven2/org/jetbrains/annotations/26.0.1/annotations-26.0.1.jar")

lint_classpath="$cloud_dir/lint-classpath.txt"
cat > "$lint_classpath" <<EOF
$ANDROID_HOME/platforms/android-$compile_sdk/android.jar
$kotlin_stdlib
$ann_jar
$ep_jar
$jb_jar
EOF

# 7. Write env.sh and wire into interactive shells
env_file="$cloud_dir/env.sh"
cat > "$env_file" <<EOF
export JAVA_HOME="$JAVA_HOME"
export ANDROID_HOME="$ANDROID_HOME"
export LINT="$lint_bin"
export KOTLIN_STDLIB="$kotlin_stdlib"
export COMPILE_SDK="$compile_sdk"
export DITTOMARK_TEST_CLASSPATH="$type_cp"
export DITTOMARK_TEST_LINT_CLASSPATH="$lint_classpath"
export PATH="\$JAVA_HOME/bin:$cloud_dir/bin:\$HOME/.cargo/bin:\$PATH"
EOF

for rc in "$HOME/.bashrc" "$HOME/.profile"; do
  if [ -f "$rc" ] && ! grep -q "dittomark-cloud/env.sh" "$rc" 2>/dev/null; then
    echo "[ -f \"$env_file\" ] && . \"$env_file\"" >> "$rc"
  fi
done

say "done. Source $env_file (already added to ~/.bashrc and ~/.profile)."
