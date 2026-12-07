# leetcode-rs

My LeetCode solutions in Rust, plus a small CLI called `lc` that handles the boring parts.

I didn't want to create a file, wire up the module and copy the same test boilerplate every time I started a problem. `lc` does that, so I can get to the actual puzzle.


## Getting started

You'll need Rust 1.85 or newer (this project uses the 2024 edition).

```bash
git clone https://github.com/NamelessProj/leetcode-rs.git
cd leetcode-rs
cargo run -- list
```

Solutions are compiled into the binary, so `cargo run --` is the easiest way to use `lc`: it rebuilds whenever you've changed something. The examples below leave that prefix out, so read `lc list` as `cargo run -- list`.


## Commands

| Command | What it does |
| --- | --- |
| `lc list` | Lists every problem in the repo |
| `lc new <id> <slug>` | Creates a solution file and registers it |
| `lc run <id or slug> <args...>` | Runs a solution with your own input |
| `lc test <id or slug>` | Runs tests for one problem (`-n` shows `println!` output) |
| `lc delete <id or slug>` | Removes one problem |
| `lc clear` | Removes all problems and resets the registry |

`delete` and `clear` only show what they would remove. Add `--yes` (or `-y`) when you mean it.


## Solving a problem

Start with the problem's number and the kebab-case name:
```bash
lc new 217 contains-duplicate
```

This creates `src/problems/p0217_contains_duplicate.rs` with a function stub, a `run` function for the CLI and a test module. Fill in the solution, parse your inputs in `run`, add the examples from LeetCode as tests, then:
```bash
lc test 217
```

> [!IMPORTANT]
> The name has to start with a letter, because it becomes a Rust function name. For something like `3sum`, use `three-sum`.


## Trying your own input

Each argument is a JSON value:
```bash
lc run two-sum "[2,7,11,15]" 9
# [0, 1]
```


## Layout

```
src/
├─ commands/    one file per CLI command
├─ problems/    one file per solution, plus the registry (mod.rs)
├─ util/        JSON argument parsing
├─ cli.rs       command definitions
└─ main.rs
templates/      starting points for new problems and an empty registry
```

> [!IMPORTANT]
> `lc new` writes into `src/problems/mod.rs` just above the `// @mods-end` and `// @registry-end` comments, so leave those two in place.


## Using it for your own solutions

Fork the repo, run `lc clear --yes` to wipe my solutions, and start with `lc new 1 two-sum`, or whichever you'd like.


## License

MIT. See [LICENSE](./LICENSE).