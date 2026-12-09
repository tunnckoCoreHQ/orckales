# orckales-cli

The cargo subcommand of [Orckales](https://github.com/tunnckoCoreHQ/orckales), the oracle testing toolkit for Rust. It builds one binary, `cargo-orckales`.

```sh
cargo install --locked orckales-cli
```

| Command | What it does |
| --- | --- |
| `cargo orckales gaps` | Changes the production code that the properties own with `cargo-mutants`, and reports each change that no law rejects. |
| `cargo orckales lint` | Runs the oracle lints through `cargo dylint`. |
| `cargo orckales skill` | Prints the main agent skill, which names the other skills and the reference documents. |
| `cargo orckales skill <name>` | Prints one skill. |
| `cargo orckales skill --json` | Prints every skill as one line of JSON each. With a name, it prints that skill only. |
| `cargo orckales skill --write [--claude]` | Writes a pointer to each skill under `.agents/skills`, and under `.claude/skills` too. It skips the files that exist. |
| `cargo orckales docs` | Lists the reference documents: the name of each one and what it is. |
| `cargo orckales docs <name>` | Prints one reference document. |
| `cargo orckales docs --json` | Prints every reference document as one line of JSON each. With a name, it prints that document only. |

The gap check needs `cargo-mutants` on the path, and the lints need `cargo-dylint` and `dylint-link`. The gap check runs on Unix systems.

The skills and reference documents are part of the binary, so they match the release that prints them. The site at [orckales.wgw.lol](https://orckales.wgw.lol/docs) publishes the same documents with a guide. The command `cargo orckales docs gaps` documents every flag, output line, class, file, and exit code of the gap check.

## License

Apache-2.0. The skills and reference documents are adapted from [TanStack Oracles](https://github.com/TanStack/oracles), which is under the MIT License. See `NOTICE`.
