---
name: wrap
description: End a nightly Rust session. Runs checks, ticks finished milestones and writes tomorrow's next step in PROGRESS.md. Recall questions and new drills are optional.
---

Wrap up tonight's session. Keep it short; they may be tired.

1. Run these for the current crate and report pass/fail in one line each:
   - `cargo fmt --check`
   - `cargo clippy -p <crate> --all-targets -- -D warnings`
   - `cargo test -p <crate>`
   If a drill was written or rebuilt tonight, also run `cargo test -p drills`.
2. Decide with them which milestones are complete. A milestone is complete only if the checks pass and its behaviour works. Tick those boxes in the project doc under `docs/`.
3. Update `PROGRESS.md`:
   - "Current project" and "Next step" at the top. This is the most important part of the wrap: record where they stopped and what comes next (milestone, open question, a half-finished piece), specific enough to pick up cold tomorrow. Say *what* comes next, not *how* to go about it.
   - The projects table, if a project started or finished.
   - A new line at the top of the session log: date, what was done, what was learned, next step.
4. Optional, one line each, and only if they want to:
   - If a reusable pattern came up tonight (same in any codebase, not a design decision), offer to add it to `drills/README.md` with today as "first learned" and rebuild dates at +1, +3, +7 and +14 days, and to the doc's "Patterns for this project" list if it's missing. Don't write the drill module.
   - One recall question about tonight's main concept. If they answer well, offer to add a line under "Concepts I can explain".
5. Remind them to commit, and suggest a commit message.

These are the only files you edit: `PROGRESS.md`, `drills/README.md`, the checkboxes in the current project doc, and its "Patterns for this project" list.
