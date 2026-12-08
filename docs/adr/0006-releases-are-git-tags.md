# Releases are git tags

Orckales is not uploaded to crates.io. A release is a tag `v<version>` on `master`, and users install with `cargo install --git <repository> --tag v<version> orckales-cli` and depend on `orckales-core` by `git` and `tag`. The project has no crates.io account, so the crates stay ready to publish: CI runs `cargo publish --workspace --dry-run` on every push.

## Consequences

- `cargo orckales lint` fetches the lints from the repository at the tag of the running binary.
- The lints package is `publish = false` and has no crates.io name to keep.
