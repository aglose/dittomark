# Releasing

`.github/workflows/release.yml` does the work; its header comment explains each job.

1. Set `version` in `Cargo.toml` to the new version, commit it on `main`, and tag that commit:

   ```bash
   git tag v1.2.3 && git push origin v1.2.3
   ```

2. Wait for the `Release` run of the tag. Each target is built in its own leg (the gnu and Apple
   Silicon ones with PGO) and checked as an installed copy runs: unpacked into a read-only folder,
   `dittomark --version`, then a `check` of a fixture. The Linux gnu legs also fail if the binary
   needs a glibc newer than 2.28. Then `containers` runs each Linux archive in clean
   containers (gnu: `ubuntu:22.04`, `debian:12`; musl: `alpine:latest`, `ubuntu:22.04`) with
   `tools/release/check-containers.sh`. Once all of that passes, `draft` makes a **draft** release
   with the seven archives, `checksums.txt` and a build provenance attestation.

3. Open the draft on the Releases page and read the generated notes. Edit them if needed, then
   **Publish release**.

4. Publishing runs the `tap` job. It fills in the macOS cask `packaging/homebrew/dittomark.rb` from the
   release's `checksums.txt` and pushes it to
   [aglose/homebrew-tap](https://github.com/aglose/homebrew-tap) as `Casks/dittomark.rb`. It
   pushes with the `TAP_DEPLOY_KEY` secret, which is already set on this repository: the private
   half of a deploy key with write access to the tap only. Without the secret the job skips,
   saying so. Alongside it, `verify-install` installs the release with `scripts/install.sh`, with
   no token, in fresh `ubuntu:22.04`, `debian:12` and `alpine:latest` containers and on macOS,
   and checks that `dittomark --version` prints the new version
   (`tools/release/verify-install.sh v1.2.3 [IMAGE...]` runs the same check locally).

## Verifying a release

```bash
v=1.2.3
gh release download "v$v" --repo aglose/dittomark -p checksums.txt -p 'dittomark-aarch64-apple-darwin.tar.gz'
grep aarch64-apple-darwin checksums.txt | shasum -a 256 -c
gh attestation verify dittomark-aarch64-apple-darwin.tar.gz --repo aglose/dittomark

# The installer, the tap and binstall each get the new version:
curl -fsSL https://raw.githubusercontent.com/aglose/dittomark/main/scripts/install.sh | DITTOMARK_VERSION=$v sh
brew tap aglose/tap && brew trust aglose/tap   # once
brew update && brew install --cask dittomark && dittomark --version   # macOS; Linux: install.sh
cargo binstall --git https://github.com/aglose/dittomark dittomark
```

Archive names are a contract, used by `action.yml`, `scripts/install.sh`, Cargo.toml's
`[package.metadata.binstall]` and the cask: `dittomark-<target>.tar.gz` holds the bare
`dittomark` at its root, and `dittomark-x86_64-pc-windows-msvc.zip` holds `dittomark.exe`.

## Something went wrong

- A leg failed on the tag: there is no draft. Fix it on `main`, then move the tag
  (`git tag -f v1.2.3 <commit> && git push -f origin v1.2.3`), or tag the next patch version.
- The draft is wrong: delete it with its tag (`gh release delete v1.2.3 --cleanup-tag`), then tag
  and push again.
- The tap was not updated (no secret, or the push failed): re-run the `tap` job of the publish
  run. It commits only when `Casks/dittomark.rb` changes.
