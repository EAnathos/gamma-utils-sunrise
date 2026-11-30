# Development guide

This guide covers local development for Gamma Utils. Player-facing status is described in the [README](../README.md).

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

Use the dedicated Sunrise launcher instance at `/home/eanathos/.local/share/sunrise/game/instances/gamma-utils-sunrise/` with only this mod inside. Create or refresh it after each build:

```sh
cargo sunrise-mod build
INSTANCE=/home/eanathos/.local/share/sunrise/game/instances/gamma-utils-sunrise
mkdir -p "$INSTANCE/sunrise-native-mods"
cp target/sunrise-mod/gamma_utils_sunrise.smod "$INSTANCE/sunrise-native-mods/gamma_utils_sunrise.smod"
printf 'mod.gamma_utils_sunrise:true\n' > "$INSTANCE/sunrise-mods.txt"
```

Launch that instance from the Sunrise launcher for manual testing and screenshots. Keep it single-mod so screenshots and behavior checks are not polluted by other mods.

Not applicable to the initialization commit. Once hooks exist, record checks for:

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
