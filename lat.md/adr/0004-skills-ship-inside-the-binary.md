---
status: superseded by ADR-0006
---

# Skills ship inside the binary

The agent skills and the reference documents are Markdown files inside the binary, and one command prints them. This decision is superseded by [[0006-skills-and-reference-documents-have-a-command-each]].

The agent skills and reference documents are Markdown files that `cargo-orckales` includes at build time, and `cargo orckales skill <name>` prints them. The command `cargo orckales skill --write` writes a short `SKILL.md` for each skill that tells the agent to run that command. We chose pointers over full copies because a copy in a repository stays as it is when the tool is updated, and the command always prints the text of the installed release.

## Considered Options

We rejected two other ways to give the skills to an agent.

- Full copies under `.agents/skills`. Rejected: `--write` never overwrites a file, so a copy would go stale with no signal.
- Skills in a separate repository. Rejected: the skills name flags, output lines, and types, so they must change in the same commit as the code.
