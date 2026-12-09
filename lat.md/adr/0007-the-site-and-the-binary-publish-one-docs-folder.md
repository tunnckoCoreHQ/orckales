# The site and the binary publish one docs folder

The product documents live in the root folder `docs`. The site publishes them, and the binary embeds the skills and the reference documents from the same files.

The guide, the reference documents, and the skills are Markdown files in `docs`. The site in `site` reads that folder as its content and publishes the skills from `docs/skills`. The crate `orckales-cli` has the folder `docs` as a link to `../../docs`, and `include_str!` reads the documents through it. The root `skills` is a link to `docs/skills`. We chose one folder because a second copy for the site would differ from the text that the installed command prints, and nothing would show the difference.

The documents were in `crates/orckales-cli/skills` and `crates/orckales-cli/references` before. The site cannot read them there without a path into a crate, and a reader of the repository does not look for the documents of the product inside one crate.

## Consequences

The decision changes how the crate is packed and how a document is written.

- Cargo packs the files behind the link as plain files, so the published crate holds the whole folder `docs`. The step `cargo publish --workspace --dry-run` in CI proves that the packed crate builds.
- A checkout on a system without symbolic links does not build `orckales-cli`. The gap check runs on Unix only, so the crate had that limit before.
- A skill has the Agent Skills layout, `docs/skills/<name>/SKILL.md`, which the site and skill tools read as it is.
- A reference document carries its description as frontmatter. The site shows it, and `cargo orckales docs` lists it. The binary removes the frontmatter from what it prints.
- A change to a document changes the binary and the site in one commit.

## Considered Options

We rejected two other places for the documents.

- The documents stay in the crate, and the site reads `../crates/orckales-cli`. Rejected: the product documents stay hidden in one crate, and the guide, which the binary does not embed, has no place there.
- The site keeps its own copy, made by a build step. Rejected: a copy can go stale, and a second place to edit is one too many.
