# orckales-cli

## 0.1.3 — 2026-12-22

### Patch changes

- [7cd6358](https://github.com/tunnckoCoreHQ/orckales/commit/7cd63589eb3edea693f9a883c828ad43aecbf6fa) A panic of a history strategy is now a framework error of its unit, with the seed and the message of the panic. Before, it ended the whole property and looked like a broken law. The command `cargo orckales lint` without `-p` now lints every package of the workspace. Before, a root `Cargo.toml` with a package of its own hid the oracle files of the other members. The design skill says why RED and GREEN need a target directory that no other checkout writes to. The explore skill says in which order to explore several spots, and how to treat a standard that only the code follows. — Thanks @tunnckoCore!
- [245040a](https://github.com/tunnckoCoreHQ/orckales/commit/245040a0b012b5f507ba443c093887a7d5b92c63) The install page says which merges publish a nightly, and has the command that installs the nightly binary for Linux. — Thanks @tunnckoCore!
- [1bc44e9](https://github.com/tunnckoCoreHQ/orckales/commit/1bc44e9aa6a1d59131ec8fda6673de01057e7f49) The docs of `master` are at https://nightly.orckales.wgw.lol, so the docs of a nightly match its crates. The site https://orckales.wgw.lol now changes only with a release. — Thanks @tunnckoCore!
- Updated dependencies: orckales-core@0.1.3

## 0.1.2 — 2026-12-21

### Patch changes

- [fbccb35](https://github.com/tunnckoCoreHQ/orckales/commit/fbccb35da6b680edfd6246694600bb6bd539d5d2) The gap check leaves out the mutants of code that a `cfg` attribute takes out of the build with the features of the run, and one `note` line gives their count. Such a mutant was a `not-observed` gap that no law could close. A qualified call `<Type as From<Argument>>::from(value)` now reaches only the impl of `From<Argument>`, so an owned function that converts one error type no longer owns every conversion of the type. The skills and the reference documents say when a calibration failure during RED comes from the defect, where the dependency goes in a workspace, and how a driver bounds a run that does not end. — Thanks @tunnckoCore!
- Updated dependencies: orckales-core@0.1.2

## 0.1.1 — 2026-12-09

### Patch changes

- [e240b52](https://github.com/tunnckoCoreHQ/orckales/commit/e240b520addd8df31ecd3f195c1e30b41860321f) The skill that `cargo orckales skill` prints, and that the site serves as `/skill.md`, now says how to install `cargo orckales` when it is missing. — Thanks @tunnckoCore!
- Updated dependencies: orckales-core@0.1.1

## 0.1.0 — 2026-12-09

### Minor changes

- [dc6fb35](https://github.com/tunnckoCoreHQ/orckales/commit/dc6fb35aaef18cf33cfee99767da8b78dc92cfc8) First release, on crates.io. — Thanks @tunnckoCore!

### Patch changes

- [4bcdea7](https://github.com/tunnckoCoreHQ/orckales/commit/4bcdea775907f647fd0c74d101e8d463177abb7b) The docs are now at https://orckales.wgw.lol: a guide, the reference documents, and the skills. The binary embeds the same files, and the commands `cargo orckales skill` and `cargo orckales docs` print them as before. — Thanks @tunnckoCore!
- [20c9ca6](https://github.com/tunnckoCoreHQ/orckales/commit/20c9ca6601d8a9d1aa12937edf3aa2a535a23ded) Install from crates.io. The READMEs, the skills, the reference documents, and the pointers that `cargo orckales skill --write` writes name `cargo install --locked orckales-cli`. — Thanks @tunnckoCore!
- [5fd17e4](https://github.com/tunnckoCoreHQ/orckales/commit/5fd17e4e1a8e4d69aa11da768f85d9f99d99c8d5) A release has `cargo-orckales` for Linux x86_64 and Linux arm64, and the `.crate` file of each crate, as assets. A nightly version has the UTC date of its commit, as in `0.1.0-nightly.20261209.27`, and the GitHub prerelease `nightly` always holds the last nightly. — Thanks @tunnckoCore!
- Updated dependencies: orckales-core@0.1.0

