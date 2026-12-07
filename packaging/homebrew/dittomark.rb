# Homebrew formula for the aglose/homebrew-tap tap: brew install aglose/tap/dittomark
# .github/workflows/release.yml (job `tap`) fills in the version and each archive's checksum from
# the release's checksums.txt (tools/release/homebrew-formula.sh) and pushes the result to the tap
# as Formula/dittomark.rb; this copy is the template. Each SHA256_<target> placeholder becomes the
# checksum of dittomark-<target>.tar.gz.
# It installs the prebuilt release binary: one self-contained file, no build dependencies.
class Dittomark < Formula
  desc "Detekt, Android lint and ktlint rules for Kotlin in one fast binary"
  homepage "https://github.com/aglose/dittomark"
  version "@VERSION@"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "https://github.com/aglose/dittomark/releases/download/v@VERSION@/dittomark-aarch64-apple-darwin.tar.gz"
      sha256 "@SHA256_aarch64-apple-darwin@"
    end
    on_intel do
      url "https://github.com/aglose/dittomark/releases/download/v@VERSION@/dittomark-x86_64-apple-darwin.tar.gz"
      sha256 "@SHA256_x86_64-apple-darwin@"
    end
  end

  # The glibc builds (glibc 2.28 or newer), which can load rule plugins.
  on_linux do
    on_arm do
      url "https://github.com/aglose/dittomark/releases/download/v@VERSION@/dittomark-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "@SHA256_aarch64-unknown-linux-gnu@"
    end
    on_intel do
      url "https://github.com/aglose/dittomark/releases/download/v@VERSION@/dittomark-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "@SHA256_x86_64-unknown-linux-gnu@"
    end
  end

  def install
    bin.install "dittomark"
  end

  test do
    system bin/"dittomark", "--version"
  end
end
