# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rust CLI tool for team todo management, optimized for LLM usage. Binary name is `td`.

## Build Commands

```bash
cargo build              # Build debug
cargo build --release    # Build release
cargo run -- <args>      # Run with arguments (e.g., cargo run -- add "task")
cargo test               # Run tests
cargo clippy             # Lint (CI enforces -D warnings)
cargo fmt --check        # Check formatting
cargo install --path .   # Install locally
```

Cross-compilation uses `cross` (install via `cargo install cross`):
```bash
make cross-all           # Build for all platforms (linux/macos/windows, x64/arm64)
```

## Architecture

```
src/
├── main.rs           # Entry point, parses CLI and calls handlers
├── lib.rs            # Module exports
├── cli/
│   ├── commands.rs   # Clap CLI definitions (Commands enum, Args structs)
│   └── handlers.rs   # Command execution logic
├── db/
│   ├── schema.rs     # SQLite table creation
│   └── queries.rs    # TodoStore with CRUD operations
├── models/
│   ├── todo.rs       # Todo, NewTodo, UpdateTodo structs
│   ├── priority.rs   # Priority enum (High, Medium, Low)
│   └── config.rs     # Config struct, OutputFormat enum
├── output/
│   └── formatter.rs  # Output formatting (compact, json, table)
└── error.rs          # Error types
```

**Data flow**: `main.rs` → `handlers.rs` → `queries.rs` (TodoStore) → SQLite. Handlers load `Config` and create `Formatter`, then delegate to `TodoStore` for persistence.

## Key Patterns

- **Output formats**: Compact (default, pipe-delimited for LLM parsing), JSON, Table
- **Compact output symbols**: `+id` added, `✓id` done, `^id` undone, `~id` edited, `-id` deleted
- **Priority symbols**: `!` high, `-` medium, `.` low
- **Config location**: `~/.config/todoist/config.toml`
- **DB location**: `~/.local/share/todoist/todos.db` (SQLite)

## CLI Commands

`td init` | `td add` | `td list` (alias: `ls`) | `td done` | `td undone` | `td edit` | `td delete` (alias: `rm`) | `td config`
