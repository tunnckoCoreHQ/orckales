# Orckales

This vault says how Orckales is built and why. Orckales is an oracle testing toolkit for Rust: the library `orckales-core`, the cargo subcommand `cargo orckales`, and the dylint library `orckales_lints`.

The documents for users of Orckales are not in this vault. They are the guide, the reference documents, and the skills in [[docs]], which the site and the binary both publish. See [[website]].

## Reading order

Read [[overview]] first, then the page that covers your change.

1. [[overview]] says what the project is for and where it starts.
2. [[structure]] says where each part lives and what each module owns.
3. [[architecture]] says how a property runs, how the gap check runs, and what the two halves send to each other.

## Pages

Each page covers one topic. The glossary at [[docs/reference/glossary.md]] owns the terms of oracle testing, and the root `GLOSSARY.md` is a link to it.

- [[overview]]: the purpose, the stack, the key concepts, and the entry points
- [[structure]]: the directory tree, the key files, and the module boundaries
- [[architecture]]: the two halves, the data flow, and the evidence protocol
- [[development]]: the tools, the commands that CI runs, the conventions, and the release
- [[website]]: the docs site, its build, and its deploy to Cloudflare
- [[adr]]: the decisions that shaped the design
