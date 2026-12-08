# orckales-cli

The cargo subcommand of [Orckales](https://github.com/tunnckoCoreHQ/orckales), the oracle testing toolkit for Rust. It builds one binary, `cargo-orckales`.

```sh
cargo install --locked --git https://github.com/tunnckoCoreHQ/orckales --tag v0.1.0 orckales-cli
```

| Command | What it does |
| --- | --- |
| `cargo orckales gaps` | Changes the production code that the properties own with `cargo-mutants`, and reports each change that no law rejects. |
| `cargo orckales lint` | Runs the oracle lints through `cargo dylint`. |
| `cargo orckales skill` | Prints the main agent skill, which names the other skills and the reference documents. |
| `cargo orckales skill <name>` | Prints one skill or one reference document. |
| `cargo orckales skill --json` | Prints every skill and reference document as one line of JSON each. |
| `cargo orckales skill --write [--claude]` | Writes a pointer to each skill under `.agents/skills`, and under `.claude/skills` too. It skips the files that exist. |

The gap check needs `cargo-mutants` on the path, and the lints need `cargo-dylint` and `dylint-link`. The gap check runs on Unix systems.

The skills and reference documents are part of the binary, so they match the release that prints them. `cargo orckales skill gaps` documents every flag, output line, class, file, and exit code of the gap check.

## License

Apache-2.0. The skills and reference documents are adapted from [TanStack Oracles](https://github.com/TanStack/oracles), which is under the MIT License. See `NOTICE`.
