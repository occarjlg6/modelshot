# Building and reviewing packages

The repository is a development build. Licensing, disclosure arrangements and public distribution remain owner decisions. The following process creates review artifacts. It never publishes to a registry or release page.

## Native local build

Use a clean checkout, [the platform prerequisites](INSTALL.md) and Python 3.11 or newer. Run the [contribution checks](../CONTRIBUTING.md) first. Then run these commands from the workspace root.

```sh
cargo build --workspace --release --frozen
python3 scripts/package.py --smoke-test
```

On Windows use `python` or `py -3.12` for the second command. The script reads the release version from the workspace manifest and the host target from `rustc -vV`. A build with an explicit target such as `cargo build --workspace --release --frozen --target x86_64-pc-windows-gnu` needs the same `--target x86_64-pc-windows-gnu` option on the packaging command. An explicit `CARGO_TARGET_DIR` is honored. Omit `--smoke-test` when cross-compiling. The native smoke test extracts the newly built archive into a temporary directory, runs the packaged CLI with a fresh data folder and no model keys, and checks the demo, comparison, HTML export, example pack, index reconstruction and preference recovery. It also checks that the original evidence survives recovery. Cross-compilation alone does not establish runtime compatibility.

The default output folder is `dist/`. Use `--dest FOLDER` for a separate review. The script refuses to overwrite a package or checksum. It reads a fixed list of binaries, guides, examples and any recognized license or notice files. It rejects missing, empty and linked inputs. The desktop executable uses an application bundle on macOS. ZIP entries carry fixed timestamps and file modes. Builds can still differ by toolchain, path, dependency, compression library and target. The script verifies ZIP integrity and writes an adjacent SHA-256 file.

## Verify the extracted package

1. Verify [the checksum](INSTALL.md#from-a-review-package) from a trusted source. Extract into a fresh private directory and inspect the file list. Check the absence of user data, credentials, snapshots and build directories.
2. Set `MODELSHOT_HOME` to a temporary directory. Run the packaged CLI with `--version`, `init`, `demo` and `verify`. Capture a mock run, recheck, compare and export as in [the guide](USAGE.md). Open the report offline. Remove the test index and verify that history reconstructs from the original files.
3. Launch the packaged desktop client. Check the offline example, inspection, failed-answer filters, comparison, human review, restart and export. Use a standard user account and standard OS protections.
4. Record the source commit, target, toolchain, test results, package checksums and known failures. Explicitly identify cross-compilation, virtual machines, headless tests and native runs.

## Workflow and release gates

The [package workflow](../.github/workflows/package.yml) is manual only. It tests and builds on Ubuntu, Windows and macOS, runs the offline smoke test against the extracted package, then uploads a ZIP and SHA-256 file as short-lived workflow artifacts for seven days. It has read-only repository permissions and no model credential dependency. Check account limits and repository visibility before dispatch. Public workflow artifacts may be accessible to others. No automatic publishing, tagging, signing or release step is configured.

Before public distribution, settle the project license and third-party notice obligations. Establish private disclosure and supported-version policies. Review dependencies, security and methodology. Validate native binaries, OS requirements, code signing and macOS notarization. Choose release authorization and an authenticated checksum channel. Keep `publish = false` on application crates unless a separate registry release is explicitly approved.
