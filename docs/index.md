---
updated: 2026-12-08
---

# Documentation Index

> Last updated: 2026-12-08

This directory describes how Orckales is built. The documents for users of Orckales are the skills and reference documents under `crates/orckales-cli/`, which `cargo orckales skill <name>` and `cargo orckales docs <name>` print.

## Reading Order for New Agents

1. **[overview.md](overview.md)**: what the project is for and where it starts
2. **[structure.md](structure.md)**: where each part lives
3. **[architecture.md](architecture.md)**: how a property runs and how the gap check runs

## All Documentation

| Document | Description |
| --- | --- |
| [overview.md](overview.md) | Purpose, stack, key concepts, entry points |
| [structure.md](structure.md) | The directory tree, key files, module boundaries |
| [architecture.md](architecture.md) | The two halves, the data flow, the evidence protocol |
| [development.md](development.md) | Tools, the commands CI runs, conventions, release steps |
| [GLOSSARY.md](../GLOSSARY.md) | The terms of oracle testing |
| [adr/](adr/) | The decisions that shaped the design |
| [references/api.md](../crates/orckales-cli/references/api.md) | The library API, as shipped to users |
| [references/gaps.md](../crates/orckales-cli/references/gaps.md) | The gap check, as shipped to users |

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: `cargo orckales docs` prints the reference documents
