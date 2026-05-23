This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build            # debug build
cargo build --release  # release build
cargo run -- <args>    # run with arguments, e.g. cargo run -- list --table
cargo check            # fast type/borrow check without producing a binary
cargo clippy           # lint
```

## Architecture

The project is split into two files:

- **`src/lib.rs`** — all logic: `Task` (id, text, done) and `TaskList` (loads/saves tasks, exposes operations). `TaskList::new()` reads `tasks.txt` from the current working directory on construction, parsing each line as `ID,text,done`. Every mutating method rewrites the file in full.
- **`src/main.rs`** — thin CLI dispatcher: collects `env::args`, matches on `args[1]` (the subcommand), delegates to `TaskList`.

## Install

Now you can install tm_cli only on MacOS and Linux.
To install, you must have Rust and Cargo: https://rustup.rs

```bash
  # */tm_cli
  sudo chmod +x install.sh | ./install.sh
```

### Storage format

Tasks are persisted in `tasks.txt` (relative to CWD) as plain CSV lines:

```
1,Buy milk,false
2,Write tests,true
```

IDs are assigned as `last_id + 1` and are **not** re-sequenced after removal, so gaps can appear. The `done` command toggles completion rather than setting it.

### CLI surface

| Command           | Effect                                                                      |
| ----------------- | --------------------------------------------------------------------------- |
| `tm init`         | Create `tasks.txt` in CWD (also auto-created by any other command)          |
| `tm list`         | Print tasks inline                                                          |
| `tm list --table` | Print tasks via `comfy_table`                                               |
| `tm add <text>`   | Append a new task (`<text>` is a single CLI token — quote multi-word tasks) |
| `tm done <id…>`   | Toggle done flag for each id                                                |
| `tm remove <id…>` | Delete tasks by id                                                          |
| `tm reset`        | Truncate `tasks.txt`                                                        |
| `tm help`         | Prints brief usage (stub)                                                   |

The `--global` flag is parsed in `main.rs` but has no effect yet.

### Known issues

- `run()` in `main.rs` indexes `args[1]` before checking `args.len()`, so running `tm` with no arguments panics instead of printing the help hint.
- `remove_task` rewrites the file correctly but does not update `self.tasks`, leaving in-memory state stale if additional methods are called on the same `TaskList` instance afterward.
