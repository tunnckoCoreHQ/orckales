# orckales_lints

The [dylint](https://github.com/trailofbits/dylint) lints of [Orckales](https://github.com/tunnckoCoreHQ/orckales). Run them with `cargo orckales lint`.

The lints apply to oracle files only. A Rust file is an oracle file when one of its lines starts with `oracle_property!` or `orckales_core::oracle_property!`.

| Lint | Rejects |
| --- | --- |
| `orckales_unit_test` | A `#[test]`, `#[rstest]`, or `#[test_case]` function. An oracle file holds properties only. |
| `orckales_disabled` | `#[ignore]` or `#[should_panic]`. A property that does not run judges nothing. |
| `orckales_raw_proptest` | `proptest!`, `prop_state_machine!`, or a `TestRunner`. A raw campaign has no law record, no calibration, and no reach. |
| `orckales_impure_model` | A clock, the environment, a sleep, or a random number in `model`, `check`, or `reached`. |

Every lint is at level `forbid`, so an `#[allow]` in the file does not turn it off.

This package is outside the workspace. It builds with the nightly toolchain that its `rust-toolchain.toml` pins, and `cargo test` in this directory runs one UI test for each lint.

## License

Apache-2.0.
