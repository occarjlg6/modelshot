# Upstream notices for review packages

These files apply only to third-party dependencies. Modelshot itself is under the [Apache License 2.0](../../LICENSE).

Some crates omit the license files from the root of their upstream workspace. The packager reads the `.cargo_vcs_info.json` revision from the downloaded crate and looks it up in [sources.json](sources.json). It includes matching terms in `THIRD_PARTY_NOTICES.txt`. This step works offline. Multiple revisions can share a file only when the file contents match.

The directories follow the GitHub owner and repository names. For a revision and file in the catalog the original is at `https://github.com/OWNER/REPOSITORY/blob/REVISION/FILE`. Check the file at the recorded revision before changing the catalog. Review target-specific terms after dependency updates, including SDK requirements in the objc2 notice.

Some objc2 revisions link to MIT terms without including the grant text. The dispatch 0.2.0 manifest declares MIT and the corresponding revision lacks a standalone license file. For these entries the package lists the authors from Cargo and includes the permission and warranty paragraphs from the [SPDX MIT text](https://github.com/spdx/license-list-data/blob/8ef412df51e71cd92dafdf837676973375627222/text/MIT.txt). No year or copyright holder has been inferred. Preserve any additional upstream notices found on review.

`origin` is for a crate that contains code of another project. The file comes from that project, at the revision in `origin`, and `revisions` still names the revision of the crate. The `zmij` crate ports the C++ library `vitaut/zmij`, and the Vello crates contain code of `linebender/tiny-skia`, which in turn follows Skia. `crates` names the crates whose own files do not mention that code. When an update changes the revision of one of them, the packager stops until the new revision is reviewed and added.

[BUNDLED.txt](BUNDLED.txt) opens every `THIRD_PARTY_NOTICES.txt`, followed by [BUNDLED-linux.txt](BUNDLED-linux.txt) in the package for Linux. It covers what no crate declares: files inside a crate with an owner or license of their own, the libraries of the system toolchain and the data that Modelshot includes. Check it when one of the crates that it names changes version.

The packager also reads the comments at the top of the source files and the terms in the XML files that describe Wayland and EGL. It adds a notice found there when the license files of the crate do not have the same holder and permission. Files of one crate that repeat the same terms for the same holders are listed under one text.

The package also contains the host Rust toolchain's standard library notices. Check native libraries and distribution obligations separately. The inventory includes some optional and build-only crates.
