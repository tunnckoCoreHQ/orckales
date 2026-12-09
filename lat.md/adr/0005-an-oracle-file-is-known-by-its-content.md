# An oracle file is known by its content

A Rust file is an oracle file when one of its lines starts with `oracle_property!` or `orckales_core::oracle_property!`. The lints apply to such files only.

TanStack Oracles, which Orckales follows, finds oracle files by name. We chose content because a Rust property can live in any test target or module, and a name rule would let a property in a file with another name escape every lint. The name `tests/<subject>_oracle.rs` stays a convention.
