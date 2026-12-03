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

The build writes the mod package to `target/sunrise-mod/gamma_utils_sunrise.smod`. Commit `Cargo.lock` for this native mod.

At the scaffold stage, `cargo sunrise-mod check` validates metadata and `cargo test` exercises `src/gamma.rs`. Feature hooks do not exist yet.

## In-game verification

Not applicable to the initialization commit. Once hooks exist, use a separate Sunrise launcher instance with the mod enabled and record checks for:

1. Toggling and stepping brightness within configured bounds.
2. Reset paths on disconnect, level unload and world change.
3. Fog and night-vision approximations in dark areas, caves and weather.
4. Behaviour with shader packs active and inactive.
5. Multiplayer join/leave with only the client installing the mod.

Record the Sunrise build and selected settings when reporting a brightness, input or rendering issue. To run directly, use `cargo sunrise-mod run --resources <prepared-resources> -- --world <world>` with resources prepared from the user's own Java Edition install; never download Mojang files.

## Project map

```text
assets/gamma_utils_sunrise/lang/  Settings labels and keybind names (planned)
docs/architecture.md              Verified SDK findings and implementation decisions
src/lib.rs                        Sunrise hook surface (empty at scaffold stage)
src/gamma.rs                      Pure brightness arithmetic
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit and pull request conventions.