# Building and reviewing packages

Publishing a version is a decision of the owner. The following process creates the packages in a private draft. It never publishes to a registry or release page.

## Native local build

Use a clean checkout, [the platform prerequisites](INSTALL.md) and Python 3.11 or newer. Run the [contribution checks](../CONTRIBUTING.md) first. Then run these commands from the workspace root.

```sh
cargo build --workspace --release --frozen
python3 scripts/package.py --smoke-test --check-window
```

On Windows use `python` or `py -3.12` for the second command. The MSVC desktop build uses the installed Windows SDK to embed an Explorer icon and product version. The review workflow statically links the Visual C++ runtime into both programs. It checks imports with `dumpbin /dependents` to catch a dependency on a separate Visual C++ Redistributable. To match this manually, set `$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-Ctarget-feature=+crt-static"` in the build PowerShell session and pass `--target x86_64-pc-windows-msvc` to both Cargo and the packager. Rebuild the binaries to pick up runtime security fixes. Review the MSVC redistribution terms for public distribution. On macOS, the packager uses the system `sips`, `iconutil` and `codesign` tools to assemble and ad hoc sign the final app bundle. It verifies the signature after extraction. This local seal carries no publisher identity and does not provide notarization. Build the Mac ZIP on a Mac. The script reads the release version from the workspace manifest and the host target from `rustc -vV`. A build with an explicit target such as `cargo build --workspace --release --frozen --target x86_64-pc-windows-gnu` needs the same `--target x86_64-pc-windows-gnu` option on the packaging command. An explicit `CARGO_TARGET_DIR` is honored. Omit both checks when cross-compiling. Omit only `--check-window` on a machine without a graphical session. The window test launches the extracted desktop with temporary local storage, checks for a light work area beside a slightly darker sidebar in its rendered pixels, then closes the app. It saves no screenshot. A blank window, early exit or timeout fails the check. The native smoke test extracts the newly built archive into a temporary directory, runs the packaged CLI with a fresh data folder and no model keys, and checks a recheckable demo, a partial run, failure filtering, the legacy reader, a complete comparison, HTML export, aggregate redaction, the example pack, index reconstruction and preference recovery. It runs the packaged [independent checker](../examples/check_pair.py) against the mock files and checks that the original evidence survives recovery. Cross-compilation alone does not establish runtime compatibility.

The default output folder is `dist/`. Use `--dest FOLDER` for a separate review. The script refuses to overwrite a package or checksum. It reads a fixed list of binaries, guides and examples, with `LICENSE` and `NOTICE`. It rejects missing, empty and linked inputs. The desktop executable uses an application bundle on macOS. ZIP entries carry fixed timestamps and file modes. Builds can still differ by toolchain, path, dependency, compression library and target. The script verifies ZIP integrity and writes an adjacent SHA-256 file. Each ZIP includes `BUILD_INFO.json` with the version, target, toolchain, lockfile SHA-256 and workflow commit when available. This metadata supports review and carries no proof of authorship.

The packager runs `cargo metadata --frozen --filter-platform TARGET` and adds `THIRD_PARTY_NOTICES.txt`. It includes a list of the target's registry dependencies, unmodified source download links, declared license expressions and available notice files, including font terms. [BUNDLED.txt](../scripts/notices/BUNDLED.txt) comes first, with the material that no crate declares, and notices that stand only in source files are added to their crate. When crates omit workspace-level terms, the packager matches [stored upstream notices](../scripts/notices/README.md) to Cargo's exact source revision. It includes `RUST_STDLIB_NOTICES.html` from the official Rust toolchain. Identical texts are listed once with all matching crate paths. On macOS `Modelshot.app` holds both files, `LICENSE` and `NOTICE` in `Contents/Resources` too, because most people move the app alone out of the package. The graph can include optional packages or build tools. Review entries without bundled texts, native libraries, the Rust runtime, source-availability obligations and assets before distributing any binary. The license of the Inter typeface comes from `crates/modelshot-card/assets/fonts/`, because no crate brings it. The Modelshot code itself is under the [GNU AGPL 3.0](../LICENSE).

`MANUAL.pdf` is written by the packaged command-line program itself, so it always describes the binaries beside it. A package for a target that this host cannot run is made without the file, and the script says so.

### Linux compatibility

Build against the oldest glibc you intend to support and test both binaries on each target distribution. A newer development host can introduce loader warnings even for optional libc symbols. The local x86-64 compatibility check used Rust 1.100.1 in the official `rust:1-slim-bookworm` image at index digest `sha256:2894403668800b13e1f4fb1bc7ef3e24698c7521f25881f689eca511ee1a961e` with glibc 2.36. The container used a prepopulated Cargo registry, disabled networking, and ran both `cargo build --frozen --workspace --release` and `cargo test --frozen --workspace --release`. Only trusted workspace code and dependencies were built. This is separate from testing submitted programs in the evaluation sandbox. The manual workflow uses an Ubuntu 22.04 x86-64 runner and a virtual X11 display. Check actual library requirements before claiming support for another distribution.

## Verify the extracted package

1. Verify [the checksum](INSTALL.md#from-a-package) from a trusted source. Extract into a fresh private directory and inspect the file list. Check the absence of user data, credentials, snapshots and build directories.
2. Set `MODELSHOT_HOME` to a temporary directory. Run the packaged CLI with `--version`, `init`, `demo` and `verify`. Capture a mock run, recheck, compare and export as in [the guide](USAGE.md). Open the report offline. Remove the test index and verify that history reconstructs from the original files.
3. Repeat the [preview acceptance exercise](QA_REVIEW.md#what-to-try-first). Confirm missing answers remain visible. Inspect the aggregate export for identifiers and costs. On a clean Linux install without a graphical session, the CLI should still work and the desktop should exit with setup guidance.
4. Launch the packaged desktop client. Check the offline example, inspection, failed-answer filters, comparison, human review, restart and export. Use a standard user account and standard OS protections. For scripted X11 testing, send `WM_DELETE_WINDOW` and check the process exit status. Destroying the X11 window directly can cause a panic in the windowing library.
5. Record the source commit, target, toolchain, test results, package checksums and known failures. Explicitly identify cross-compilation, virtual machines, headless tests and native runs.

## Package workflow

The [package workflow](../.github/workflows/package.yml) accepts manual dispatch from the repository owner on the default branch. The four targets are Apple Silicon, Intel Mac, Windows x64 MSVC and Linux x86-64. It checks the Rust host triple, runs formatting, Clippy and release tests, then exercises the CLI and the desktop **from the ZIP**. It needs no model credentials. Each platform finishes independently. Workflow logs in a public repository are public.

With **Tag** empty, the workflow runs the checks and keeps no packages. With a tag it also creates a **draft** release for the current commit of `main` and attaches each package that passes. The tag has to match the version in `Cargo.toml`.

| Tag | For | Release notes | Marked as |
| --- | --- | --- | --- |
| `v0.3.0-preview.4` | The owner, to try a build | Optional | Pre-release |
| `v0.3.0-alpha.1` | The public, before the final version | Required | Pre-release |
| `v0.3.0` | The public | Required | Release |

The notes are a file with the name of the tag in [`docs/releases/`](releases), and the workflow copies them into the draft. Links in them have to be complete addresses. When a new version is public, change the address of the known limits in the [README](../README.md).

```sh
gh workflow run package.yml -f tag=v0.3.0-alpha.1
```

Only the owner sees a draft, and no workflow publishes it. To release, review the draft on the [releases page](https://github.com/occarjlg6/modelshot/releases) and press **Publish release**. GitHub creates the Git tag at that moment, and the website is deployed again so that the download page offers the version. The install scripts read the releases page and offer it at once. While there is no final version, they take the newest pre-release, so publish no preview after an alpha.

The workflow builds the programs with the tag in `MODELSHOT_RELEASE`. **Show version** in the app, `modelshot --version` and the printed manual then say `0.3.0-alpha.2`. The packages, the version information of Windows and macOS, and the snapshots keep the number in `Cargo.toml`. `v0.3.0-alpha.1` was built before this and says `0.3.0`. So does a build from the source code.

The repository has [immutable releases](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases): the files of a published version cannot be changed, and its tag cannot be used again, also after deleting the release. The title and the notes can. Correct a fault with the next version.

To take a version back, delete its release. The download page and the scripts then stop offering it. Copies that people have stay with them.

When a platform fails for a reason outside the code, **Re-run failed jobs** adds the missing package to the same draft. After a change of the code, delete the draft and start again.

The jobs of this workflow have permission to write repository contents, to create the draft and attach files to it. Checkout does not keep credentials. The last step checks draft status, version, tag and commit again before each upload. It verifies the checksum and never overwrites a file. No step uploads public workflow artifacts. Packages are compiled from nothing, without the stored dependencies of the [ordinary checks](../.github/workflows/check.yml), which cannot write to the repository.

## Owner checklist

- [ ] Select the correct build for each test machine using [installation](INSTALL.md). Verify the checksum against an independently trusted copy. Test extracting into a path with spaces. Check the version and app icon.
- [ ] Follow [START_HERE](../START_HERE.txt) as a normal user without credentials. Verify that 22 of 25 were right before and 15 now, export an offline report and reopen the snapshot. Repeat after switching displays or changing scaling. Try keyboard navigation, file dialogs, quitting and relaunching.
- [ ] Move a synthetic `.modelshot` file to another OS. Load it without its original index and verify that the prompts, answers, deductions and content ID agree. Review [the partial-run exercise](QA_REVIEW.md#what-to-try-first).
- [ ] Record the OS, CPU, first-launch warning, result and any reproducible failure. GitHub-hosted tests do not exercise Gatekeeper on a quarantined download, SmartScreen reputation, a physical GPU or accessibility on the owner's machine.
- [ ] In [repository security settings](https://github.com/occarjlg6/modelshot/settings/security_analysis), enable [GitHub private vulnerability reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository). Verify that `gh api repos/occarjlg6/modelshot/private-vulnerability-reporting --jq .enabled` returns `true` and review [SECURITY.md](../SECURITY.md) before inviting reports. The [private report form](../.github/VULNERABILITY_REPORT.yml) only applies once private reporting is enabled. Keep the [public issue form](../.github/ISSUE_TEMPLATE/bug_report.yml) for non-sensitive examples. Choose supported versions and platforms.
- [ ] For the Windows package, read the section "Distributable Code" of the license terms of the Visual Studio version that built it. The programs contain its C runtime.
- [ ] Approve dependency and notice obligations, signing approach, checksum channel and the exact offline preview scope. Explicitly approve publication separately.

Before public distribution, settle the third-party notice obligations. Establish private disclosure and supported-version policies. Review dependencies, security and methodology. Validate native binaries, OS requirements, code signing and macOS notarization. Choose release authorization and an authenticated checksum channel. Keep `publish = false` on application crates unless a separate registry release is explicitly approved.

## Download verification for maintainers

The repository's Releases page hosts the files of a draft, which only the owner sees. Use a fresh download directory, the draft ID, the trusted 40-character commit and the four target suffixes in [installation](INSTALL.md#from-a-package). Download each ZIP together with its adjacent checksum. From a checked-out revision with Python 3.11+ run the following in a shell that expands wildcards.

```sh
python3 scripts/verify_download.py --all-platforms --commit "$COMMIT" downloads/*.zip
```

For a single download, pass the path to one ZIP and omit `--all-platforms`. The checker reads the detached checksum and the embedded build identity without extracting binaries. Compare SHA-256 against the separate native job notices before distributing. Reject any incorrect revision, unexpected platform or unmatched checksum. Review signatures and publisher identity independently.
