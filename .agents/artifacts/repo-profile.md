# Repository Profile

## Project Structure — Confirmed

- Cargo package root: `Cargo.toml`, `Cargo.lock`.
- Source entry point: `src/main.rs`.
- Ignored build output: `target/` (via `.gitignore`).
- Agent rules: `.agents/rules/`.
- No README, CI directory, or additional source roots.

## Main Objective — Confirmed

- Rust binary crate `finder` version `0.1.0`.
- Current status: minimal scaffold printing `Hello, world!` from `src/main.rs`.
- No more specific purpose is documented in the repository.

## Languages — Confirmed

- Rust, edition `2024`.
- Detected toolchain: `rustc 1.101.0`, `cargo 1.101.0`.
- Active Rust toolchain: `stable-x86_64-unknown-linux-gnu`.
- No `rust-toolchain.toml`.

## Frameworks — Not detected

- No framework dependencies or configuration.

## Package Managers — Confirmed

- Cargo (Rust); lockfile: `Cargo.lock`.
- Sync dependencies: `cargo fetch`.
- Add dependency: `cargo add <crate>`.
- Build locally: `cargo build`.
- Install locally: `cargo install --path .`.

## Typing Tools — Confirmed

- Rust type checking: `cargo check`.
- Config path: `Cargo.toml`.
- `rust-analyzer` installed at `/usr/lib/rustup/bin/rust-analyzer`; no project configuration.

## Linting Tools — Confirmed

- Clippy `0.1.101`: `cargo clippy --all-targets`.
- No `clippy.toml`.

## Formatting Tools — Confirmed

- rustfmt `1.12.0-stable`.
- Check: `cargo fmt --check`.
- Write: `cargo fmt`.
- No `rustfmt.toml`.

## Testing, Build, and Task Runners — Confirmed

- Build: `cargo build`.
- Run entry point: `cargo run`.
- Tests: `cargo test` (no test targets currently exist).
- No task runner configured (no `Makefile` or `justfile`).

## Other Relevant Tools — Not detected

- No CI, containers, migrations, code generation, pre-commit, docs tooling, or MCP setup.

## Post-Verification Commands — Confirmed

- Format check: `cargo fmt --check`.
- Lint: `cargo clippy --all-targets`.
- Type check: `cargo check`.
- Tests: `cargo test`.
- Build: `cargo build`.
