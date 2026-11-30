# Development guide

This guide covers local development for Gamma Utils. Player-facing behavior is described in the [README](../README.md).

## Requirements

- Rust and Cargo
- Sunrise's `cargo sunrise-mod` tool

The target Sunrise build is pinned in `sunrise-mod.toml`. The first check fetches the matching SDK into the ignored `.sunrise/` directory.

## Build and check

From the repository root:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
cargo test
```

The build writes the mod package to `target/sunrise-mod/gamma_utils_sunrise.smod`. Commit `Cargo.lock` for a native mod.

## In-game verification

Use a separate Sunrise launcher instance with the mod enabled. Check that:

1. 

Record the Sunrise build and selected settings when reporting a camera, input or behavior issue. To run directly, use `cargo sunrise-mod run --resources <prepared-resources> -- --world <world>` with resources prepared from the user's own Java Edition install.

## Project map

```text
assets/gamma_utils_sunrise/lang/  Settings labels, tooltips and keybind names
docs/architecture.md  Sunrise API findings and implementation decisions
src/lib.rs            Sunrise hooks and registration
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit and pull request conventions.
