# Skills and reference documents have a command each

This decision replaces [[0004-skills-ship-inside-the-binary]]. The command `skill` prints a skill, and the command `docs` prints a reference document.

The agent skills and the reference documents are Markdown files that `cargo-orckales` includes at build time. The command `cargo orckales skill <name>` prints a skill, and `cargo orckales docs <name>` prints a reference document. ADR-0004 gave both to `skill`. We split them because a reference document, such as the API of the library, is not a skill: an agent follows a skill, and it looks a reference document up.

The command `cargo orckales skill --write` writes a short `SKILL.md` for each skill that tells the agent to run the command of that skill, as before. We keep pointers over full copies because a copy in a repository stays as it is when the tool is updated, and the command always prints the text of the installed release.

## Considered Options

We rejected three other designs.

- One command for both, as in ADR-0004. Rejected: a name such as `api` under `skill` presents a reference document as a skill.
- Full copies under `.agents/skills`. Rejected: `--write` never overwrites a file, so a copy would go stale with no signal.
- Skills in a separate repository. Rejected: the skills name flags, output lines, and types, so they must change in the same commit as the code.
