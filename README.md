# Rust in Three Hours, for Laravel Developers

A short book that teaches Rust to PHP and Laravel developers, using one running
example: a small football matches API.

<a href="rust-in-three-hours.pdf"><img src="cover.png" alt="Book cover: Rust in Three Hours, for Laravel Developers" width="320"></a>

**[Download the PDF](rust-in-three-hours.pdf)**

## The examples

All code from the book is in [`examples/`](examples). It is one Cargo workspace
and uses the Rust version pinned in `rust-toolchain.toml` (rustup installs it for you).

| Folder | What it is | Chapters |
|---|---|---|
| `basics/` | Syntax, ownership, structs, enums, errors, traits, modules and tests | 1–8 |
| `async_demo/` | Async with Tokio | 9 |
| `matches_api/` | A small web API with Axum and SQLite (sqlx) | 10–12 |
| `deploy/` | systemd service, nginx config and a deploy script | 12 |
| `borrow_error/`, `lock_error/` | Code that **does not compile on purpose**, to show the compiler errors | 4, 9 |

### Run them

```sh
cd examples
cargo test --workspace            # build everything and run the tests
cargo run -p basics --bin ch01     # chapter 1 program
cargo run -p basics --example snippets
cargo run -p async_demo
cp matches_api/.env.example matches_api/.env
cargo run -p matches_api           # then: curl localhost:8081/health
```

To see a compiler error from the book:

```sh
cd examples/borrow_error && cargo build
```
