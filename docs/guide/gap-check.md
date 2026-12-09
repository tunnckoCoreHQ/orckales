---
description: Run the gap check, read its output, and close a gap by its class.
---

# Run the gap check

The gap check changes the production code that your properties own, one mutant at a time. It reports each change that no law rejects. Such a change is a gap.

```sh
cargo orckales gaps
```

## A run with no gap

On the demo crate of the Orckales repository, a law rejects every mutant that builds:

```text
orckales: config package orckales-demo, seed 1869767531, out target/orckales/orckales-demo
orckales: baseline pass tests/memo_oracle.rs: 1 properties, 10 units
orckales: baseline pass tests/slug_oracle.rs: 1 properties, 11 units
orckales: baseline all 2 oracle files pass
orckales: progress 1/27 unviable m034d44c8 replace Memo<K, V>::get -> V with Default::default()
orckales: progress 3/27 killed m5b47d401 replace == with != in Memo<K, V>::get
...
orckales: summary 27 mutants in owned code: 25 killed, 0 gaps, 2 unviable; 0 unowned
orckales: done completed, 0 gaps, report target/orckales/orckales-demo/summary.md
```

The report says which law rejected each mutant first. Four mutants of the demo only remove the fast path of `slugify`, and only the work bound rejects them:

| Property | Law | Mutants |
| --- | --- | --- |
| `memo-remembers` | capacity | 4 |
| `memo-remembers` | remembers | 6 |
| `slug-text` | slug text | 11 |
| `slug-text` | work bound | 4 |

## A run with gaps

On a weak suite, each gap has a class, and each class has one instruction:

```text
orckales: function src/parcel.rs#fee
orckales: gap not-observed L9 ma6b9fea3 replace > with >= in fee
orckales: gap unreached L10 m18e960e2 replace + with * in fee
orckales: function src/parcel.rs#signature
orckales: gap not-judged L18 m928f6cab replace signature -> bool with true
orckales: function src/prices.rs#in_order
orckales: gap extra-work L17 m627fdb14 replace in_order -> bool with false
orckales: function src/reference.rs#width
orckales: gap timeout L4 md431bf90 replace > with >= in width
orckales: gap crashed L5 m5aebd4b2 replace /= with *= in width
orckales: done completed, 18 gaps, report target/orckales/orckales-weak/summary.md
```

A panic, a timeout, and a rejection in the random campaign alone are gaps, not kills. A mutant counts as killed only when a law rejected it in a unit that replays. The [gap check reference](../reference/gaps.md) has the table of every class and what to do about it.

## Mutants of your own design

The tool cargo-mutants makes the mutants. To add a mutant of your own design, write it as a JSON file that names the source file, the text to find, and the text that replaces it. Give the directory of such files with `--mutants <dir>`. The check applies each one in place, judges it as the others, and restores the file.

The flag `--only <id>` runs named mutants again, and the output marks such a run as partial.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The run completed. |
| 1 | The run completed with gaps, and `--deny-gaps` is set. Use the flag in CI. |
| 2 | The check refused the run. |
| 3 | A tool failed. |

## Next

The [gap check reference](../reference/gaps.md) documents every flag, output line, class, file, and exit code.
