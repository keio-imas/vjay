# Releases

Pushing a stable version tag, such as `v0.6.0`, starts
[the Release workflow](../.github/workflows/release.yml). The GitHub Release title
is `Release v0.6.0`. The release body uses the annotated Git tag's message,
including its first line, through `gh release create --notes-from-tag`.
The workflow requires a nonempty annotated tag message and does not create tags.

## Publish a version

1. Update `workspace.package.version` in `Cargo.toml`, the four workspace package
   versions in `Cargo.lock`, and both version strings in `native/macos/Info.plist`.
2. Commit and push the changes to the release branch.
3. Write the English release message in a UTF-8 file such as
   `docs/release-notes.txt`, then create and push the annotated tag:

   ```sh
   git tag -a v0.6.0 -F docs/release-notes.txt
   git push origin v0.6.0
   ```

Tags must use `vX.Y.Z` and match the manifest, lockfile, and app bundle. Mismatched
versions fail before compilation. Formatting, strict Clippy, and workspace tests
must pass before distribution builds start. Publication requires both builds
and verified checksums. Existing releases are not overwritten; investigate a
failed run before retrying it.

## Retry after a packaging fix

Keep existing version tags unchanged. After a packaging or workflow fix reaches
`main`, start the current workflow with the original tag:

```sh
gh workflow run release.yml --ref main -f tag=v0.6.0
```

This builds the application from `refs/tags/v0.6.0`, using the release helper from
the workflow commit. Both source and tooling checkouts are pinned for the run.
The source version, tests, executable version, and asset checksums are still
validated before publishing. Re-running the original failed run uses its original
workflow and helper, so use the manual entry point when those files need fixing.
An existing published release is not overwritten.

## Assets

| Archive suffix | Native build | Contents |
| --- | --- | --- |
| `macos-aarch64.zip` | macOS Apple Silicon | `VJAY.app`, bundled Syphon |
| `windows-x86_64.zip` | Windows x64 MSVC | `vjay.exe` |

Archives are named `vjay-vX.Y.Z-<suffix>`. Each contains the MIT license, dependency
notices, documentation, sample projects, and URL importer requirements. The release
also includes `SHA256SUMS`. Archives retain dependency license files (including
nested SDK notices) under `licenses/`, a dependency catalog, and `Cargo.lock`.
Windows ZIP creation clamps out-of-range timestamps to the ZIP format's supported
dates while retaining file contents and staged modification times. This allows dependency
notices carrying Cargo's older archive timestamps to be packaged.
The publishing job alone receives repository write
permission; build jobs have read access.

These are native builds, not universal macOS binaries. macOS apps are ad-hoc signed
and verified during packaging; they are not Developer ID signed or notarized.
Windows binaries are not Authenticode signed. Camera permissions require the macOS
app bundle. NDI, the optional Windows Spout bridge, FFmpeg/ffprobe, and URL importer
tools remain external dependencies; see [Build and dependencies](BUILD.md).
Linux desktop packages are not produced. Hosted build success does not measure
playback performance or replace testing on the intended GPU and display setup.

## Local validation

Python 3.11 or later is required for the packaging helpers:

```sh
python3 scripts/release.py check --tag v0.6.0
python3 -m unittest discover -s scripts -p 'test_*.py'
cargo build --release --locked
# macOS only: include Syphon before packaging.
python3 scripts/build_syphon.py
python3 scripts/release.py package --tag v0.6.0 --target aarch64-apple-darwin
```

Use `--target x86_64-pc-windows-msvc` on Windows. Packaging checks the native
architecture and executable version, and
writes the ZIP and its checksum under `target/release-artifacts/`.
