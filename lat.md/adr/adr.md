# Decisions

Each page in this folder records one decision that is hard to reverse, with the reason for it. Read the decision before you change what it decided.

A decision that changed stays in the folder. Its page names the decision that replaced it.

- [[0001-build-on-existing-rust-tools]]: Orckales builds on proptest, proptest-state-machine, cargo-mutants, and dylint.
- [[0002-only-a-law-verdict-that-replays-kills-a-mutant]]: a panic, a timeout, and a random hit are gaps.
- [[0003-calibrations-are-methods-on-the-property]]: a property without a calibration does not compile.
- [[0004-skills-ship-inside-the-binary]]: replaced by the decision 0006.
- [[0005-an-oracle-file-is-known-by-its-content]]: the lints find an oracle file by the macro it calls.
- [[0006-skills-and-reference-documents-have-a-command-each]]: `skill` prints a skill, and `docs` prints a reference document.
- [[0007-the-site-and-the-binary-publish-one-docs-folder]]: the product documents live in `docs`, for the site and for the binary.
