# Upstream notices for review packages

These files apply only to third-party dependencies. The Modelshot project license remains a separate decision.

Some crates omit the license files from the root of their upstream workspace. The packager reads the `.cargo_vcs_info.json` revision from the downloaded crate and looks it up in [sources.json](sources.json). It includes matching terms in `THIRD_PARTY_NOTICES.txt`. This step works offline. Multiple revisions can share a file only when the file contents match.

The directories follow the GitHub owner and repository names. For a revision and file in the catalog the original is at `https://github.com/OWNER/REPOSITORY/blob/REVISION/FILE`. Check the file at the recorded revision before changing the catalog. Review target-specific terms after dependency updates, including SDK requirements in the objc2 notice.

Some objc2 revisions link to MIT terms without including the grant text. The dispatch 0.2.0 manifest declares MIT and the corresponding revision lacks a standalone license file. For these entries the package lists the authors from Cargo and includes the permission and warranty paragraphs from the [SPDX MIT text](https://github.com/spdx/license-list-data/blob/8ef412df51e71cd92dafdf837676973375627222/text/MIT.txt). No year or copyright holder has been inferred. Preserve any additional upstream notices found on review.

The package also contains the host Rust toolchain's standard library notices. Check native libraries and distribution obligations separately. The inventory includes some optional and build-only crates.
