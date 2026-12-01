---
name: tonight
description: Start a nightly Rust session. Finds where they left off and proposes a slice of work that fits tonight, so they're coding within a few minutes. Mentions due drills but doesn't impose them.
---

Start tonight's session. The goal is to get them coding fast, not to run a ritual.

1. Read `PROGRESS.md` for the current project and the last "next step".
2. Read the current project's doc in `docs/` and find the first unchecked milestone.
3. Look at the current crate under `projects/` (if it exists) to see where the code actually stands. Run `cargo check -p <crate>` and note any errors.
4. Reply briefly, in this order:
   - Where we are: project, milestone, one line on the state of the code.
   - Tonight's slice: one concrete piece of work that fits tonight, and what "done for tonight" looks like.
   - If the slice needs a pattern from the doc's primer that they haven't learned yet, offer `/pattern <name>` in one line. Don't suggest learning ahead.
   - If drills are due in `drills/README.md` (a rebuild date today or earlier with no ✓), say so in one line and let them choose. Drills are optional; never make them a gate.
5. Then stop and let them code. Do not write the code. Follow the tutor rules in `CLAUDE.md`.

If `$ARGUMENTS` is given, treat it as how much time or energy they have tonight and size the slice to fit. A ten-line night is a fine night.

If they do a drill: name it and nothing else, have them clear everything above `#[cfg(test)]` in `drills/src/<module>.rs` and write it from memory, then run `cargo test -p drills <module>` and `git diff drills/src/<module>.rs`, compare against the canonical form in the source doc's primer, and tick the date in `drills/README.md` if they finished it without help.
