#!/usr/bin/env bash
# Environment setup for Antigravity Remote Agents (invoked via .agents/environment.json).
# Installs/locates Rust, JDK 21 (Temurin 21.0.6+7, matching CI), and Android SDK platform 35,
# then pre-fetches the checksummed test classpath jars and verifies the crate builds.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

say() { echo "[greenlight setup] $*"; }

# 1. Rust toolchain
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
  say "Installing Rust (stable) via rustup..."
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable --no-modify-path
  export PATH="$HOME/.cargo/bin:$PATH"
fi
say "Rust: $(rustc --version)"

# 2. Full JDK 21 (needed by tools/ci/classpath.sh for jmods/java.base.jmod)
find_full_jdk() {
  local candidate
  for candidate in "${JAVA_HOME:-}" "$HOME/.local/jdk-21"; do
    if [ -n "$candidate" ] && [ -f "$candidate/jmods/java.base.jmod" ]; then
      echo "$candidate"
      return 0
    fi
  done
  if command -v java >/dev/null 2>&1; then
    candidate="$(java -XshowSettings:properties -version 2>&1 | sed -n 's/^ *java\.home = //p' || true)"
    if [ -n "$candidate" ] && [ -f "$candidate/jmods/java.base.jmod" ]; then
      echo "$candidate"
      return 0
    fi
  fi
  return 1
}

if jdk_dir="$(find_full_jdk)"; then
  export JAVA_HOME="$jdk_dir"
  export PATH="$JAVA_HOME/bin:$PATH"
  say "JDK: $JAVA_HOME"
elif [ "$(uname -s)" = "Linux" ]; then
  case "$(uname -m)" in
    x86_64|amd64) arch="x64" ;;
    aarch64|arm64) arch="aarch64" ;;
    *) say "Unsupported Linux arch $(uname -m) for JDK auto-install"; arch="" ;;
  esac
  if [ -n "$arch" ]; then
    jdk_dir="$HOME/.local/jdk-21"
    say "Installing Temurin JDK 21.0.6+7 ($arch) into $jdk_dir..."
    mkdir -p "$jdk_dir"
    tmp_jdk="$(mktemp /tmp/temurin21.XXXXXX.tar.gz)"
    curl --fail --silent --show-error --location --retry 3 --retry-delay 2 \
      "https://api.adoptium.net/v3/binary/version/jdk-21.0.6%2B7/linux/${arch}/jdk/hotspot/normal/eclipse" \
      -o "$tmp_jdk"
    tar -xzf "$tmp_jdk" -C "$jdk_dir" --strip-components=1
    rm -f "$tmp_jdk"
    export JAVA_HOME="$jdk_dir"
    export PATH="$JAVA_HOME/bin:$PATH"
    say "JDK installed: $("$JAVA_HOME/bin/java" -version 2>&1 | head -n 1)"
  fi
else
  say "Warning: No full JDK found (jmods/java.base.jmod missing); type fixture tests will require JAVA_HOME."
fi

# 3. Android SDK platform 35 (needed by tools/ci/lint-classpath.sh for tests/lint_types.rs)
find_android_sdk() {
  local candidate
  for candidate in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" /usr/local/lib/android/sdk "$HOME/.local/android-sdk"; do
    if [ -n "$candidate" ] && [ -f "$candidate/platforms/android-35/android.jar" ]; then
      echo "$candidate"
      return 0
    fi
  done
  return 1
}

if sdk_dir="$(find_android_sdk)"; then
  export ANDROID_HOME="$sdk_dir"
  say "Android SDK 35: $ANDROID_HOME"
elif [ "$(uname -s)" = "Linux" ] && [ -n "${JAVA_HOME:-}" ]; then
  sdk_dir="$HOME/.local/android-sdk"
  say "Installing Android SDK platform 35 into $sdk_dir..."
  mkdir -p "$sdk_dir/cmdline-tools"
  tmp_zip="$(mktemp /tmp/android-cmdline-tools.XXXXXX.zip)"
  curl --fail --silent --show-error --location --retry 3 --retry-delay 2 \
    "https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip" \
    -o "$tmp_zip"
  rm -rf "$sdk_dir/cmdline-tools/latest" "$sdk_dir/cmdline-tools/cmdline-tools"
  if command -v unzip >/dev/null 2>&1; then
    unzip -q "$tmp_zip" -d "$sdk_dir/cmdline-tools"
  else
    python3 -m zipfile -e "$tmp_zip" "$sdk_dir/cmdline-tools"
  fi
  mv "$sdk_dir/cmdline-tools/cmdline-tools" "$sdk_dir/cmdline-tools/latest"
  chmod +x "$sdk_dir/cmdline-tools/latest/bin/"*
  rm -f "$tmp_zip"
  yes | "$sdk_dir/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk_dir" --licenses >/dev/null || true
  "$sdk_dir/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$sdk_dir" "platforms;android-35" >/dev/null
  export ANDROID_HOME="$sdk_dir"
  say "Android SDK 35 installed at $ANDROID_HOME"
else
  say "Note: Android SDK 35 not installed; tests/lint_types.rs will be skipped unless ANDROID_HOME is set."
fi

# 4. Persist environment for subsequent shells
env_file="$HOME/.local/share/dittomark-env.sh"
mkdir -p "$(dirname "$env_file")"
{
  echo 'export PATH="$HOME/.cargo/bin:$PATH"'
  if [ -n "${JAVA_HOME:-}" ]; then
    echo "export JAVA_HOME=\"$JAVA_HOME\""
    echo 'export PATH="$JAVA_HOME/bin:$PATH"'
  fi
  if [ -n "${ANDROID_HOME:-}" ]; then
    echo "export ANDROID_HOME=\"$ANDROID_HOME\""
  fi
} > "$env_file"

for rc in "$HOME/.profile" "$HOME/.bashrc"; do
  touch "$rc"
  if ! grep -q 'dittomark-env\.sh' "$rc" 2>/dev/null; then
    printf '\n[ -f "%s" ] && . "%s"\n' "$env_file" "$env_file" >> "$rc"
  fi
done

if [ -w /usr/local/bin ]; then
  for bin in "$HOME/.cargo/bin/cargo" "$HOME/.cargo/bin/rustc" "${JAVA_HOME:+$JAVA_HOME/bin/java}"; do
    [ -n "$bin" ] && [ -x "$bin" ] || continue
    target="/usr/local/bin/$(basename "$bin")"
    [ -e "$target" ] || ln -s "$bin" "$target"
  done
fi

# 5. Pre-fetch checksummed CI jars and warm the Rust build
if [ -n "${JAVA_HOME:-}" ]; then
  say "Fetching type-fixture jars..."
  tools/ci/classpath.sh >/dev/null
fi
if [ -n "${ANDROID_HOME:-}" ] && [ -f "$ANDROID_HOME/platforms/android-35/android.jar" ]; then
  say "Fetching lint-type-fixture jars..."
  tools/ci/lint-classpath.sh >/dev/null
fi

say "Checking Rust crate compilation..."
cargo check --tests --locked
say "Setup complete."
