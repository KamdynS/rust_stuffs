# Rust, by hand

Where I write Rust by hand for fun, about an hour most nights. The main project is the Monkey interpreter from Thorsten Ball's *Writing An Interpreter In Go*, ported to Rust, and then maybe his compiler book after it. No deadline and no target; one long project means each night starts from last night's code.

## Projects

The interpreter is the one I'm working on. The others are ideas for later, if I feel like it.

- **[Monkey interpreter](docs/04-monkey-interpreter.md)** (current): lexer, Pratt parser, tree-walking evaluator. Large enums, recursive trees, shared environments, golden tests.
- [Command-Line Rust](docs/01-command-line-rust.md) (book, ch. 6–9): parked partway through chapter 6.
- [Your own data structures](docs/02-data-structures.md): generics, `Rc<RefCell>`, std traits.
- [HTTP server from scratch](docs/03-http-server.md): TCP, threads, `Send`/`Sync`, channels.
- [Redis clone](docs/05-redis-clone.md): async/tokio, byte parsing, persistence.

## Setup (once)

1. Install Rust with rustup: <https://rustup.rs>. The `rust-toolchain.toml` here pulls in `rustfmt` and `clippy`.
2. Install rust-analyzer in your editor.
3. Optional but useful: `cargo install cargo-watch cargo-expand`.

## Learn → drill → apply

Fluent Rust developers know a vocabulary of patterns cold: how to read a file line by line, how to write to any writer, how to collect a list of `Result`s. Discovering those through compiler errors is slow and doesn't stick, so they're taught like algorithm templates. All of this is optional; use it when a pattern keeps tripping you up:

1. **Learn.** Each project doc opens with "Patterns for this project": a canonical example of each idiom in a toy context, why it's written that way, and the common mistake. Project 01's is written; the others list the pattern names and get written up when you start them. Learn each pattern when a milestone needs it, not the whole primer at once.
2. **Drill.** Rebuild each pattern from memory as a module in `drills/`, with a test, on a spaced schedule (1 day, 3 days, 1 week, 2 weeks, then when a new project uses it). `drills/README.md` tracks what's due.
3. **Apply.** Use the patterns in the milestones. Choosing between them and fitting them to the project is the hard part, and that's where you work things out yourself.

## How a night goes

1. Open `PROGRESS.md`. It says where you stopped and what's next.
2. Code for as long as you feel like. Stop mid-task on purpose and write the next step down, so tomorrow starts fast.
3. `cargo fmt`, `cargo clippy`, `cargo test`, commit.

Drills are there if you want them. A short night is still a night.

Start each project with `cargo new projects/<name>` from the repo root; the workspace picks it up automatically.

## Working with Claude Code

`CLAUDE.md` sets Claude up as a tutor: it teaches patterns directly, gives hints on design, explains errors and reviews code, and does not write your project or drill code unless you explicitly ask. Five commands are included:

- `/tonight` picks up where you left off and proposes tonight's slice (and mentions any due drills).
- `/pattern <name>` teaches one pattern in the primer format and has you rebuild it as a drill.
- `/hint` gives the smallest nudge that could unblock you. Run it again for a bigger one.
- `/review` reviews your current work for correctness and idiomatic Rust.
- `/wrap` runs the checks and writes tomorrow's next step in `PROGRESS.md`.

## House rules

- Type every line yourself. That's the hobby.
- Design decisions are yours to work out; when you hit a wall, read the chapter the doc points to or ask for a hint.
- Each doc has an "Allowed crates" list. Stick to it; the limits are where the learning is.
- A project is done when its "Done when" list is true, not when it compiles.
- Finish the core milestones before stretch goals.
