# Development guide

This guide covers local development for Gamma Utils. Player-facing behavior is described in the [README](../README.md).

## Requirements

- Rust and Cargo
- Sunrise's `cargo sunrise-mod` tool

The target Sunrise build is pinned in `sunrise-mod.toml`. The first check fetches the matching SDK into the ignored `.sunrise/` directory.

## Build, check and test

From the repository root:

```sh
cargo test
cargo sunrise-mod check
cargo sunrise-mod build
```

The build writes the mod package to `target/sunrise-mod/gamma_utils_sunrise.smod` and the registry page archive to `target/sunrise-mod/gamma_utils_sunrise.page.tar`. Commit `Cargo.lock` for this native mod.

`cargo sunrise-mod check` scans the mod's own source and skips the mixin helper, which is compiled inside the game rather than against the mod API. Keep the helper file name distinct from every `mod name;` declaration so the scan can tell them apart.

`Cargo.toml` excludes repository-only files (`CONTRIBUTING.md`, `docs/`, `page/`, `page.toml`) from the Cargo source list. The pinned game build accepts only Cargo/source files, `assets/`, `data/` and `icon.png` in a native package, so keeping those files out avoids an `unexpected package path` warning at startup.

## The native image

Sunrise native mods do not run directly from a `.smod`. The launcher compiles all enabled native mods into a per-instance game image. Replacing only the `.smod` does not change a running image.

For the dedicated test instance:

```sh
INSTANCE=/home/eanathos/.local/share/sunrise/game/instances/gamma-utils-sunrise
cargo sunrise-mod build
cp target/sunrise-mod/gamma_utils_sunrise.smod "$INSTANCE/sunrise-native-mods/gamma_utils_sunrise.smod"
sunrise-launcher native-build --instance gamma-utils-sunrise --trust-native-code
```

Close the game before `native-build`; the launcher refuses to update a profile that is in use. Do not run the game from this guide automatically: launch it through the launcher yourself, then test. The current image was built with launcher `1.4.1`.

## In-game verification

Use the dedicated single-mod instance so screenshots and behavior are not polluted by other mods. After installing a new native image and launching it:

1. **Toggle**: press G. Chat should say exactly `[Gamma Utils] Gamma ON` and `[Gamma Utils] Gamma OFF`, with no percentage or "saved" text. The level in Options > Mods > Gamma Utils must not change when toggling.
2. **Persistence**: set a level, turn it off, then on. The same level must return. Quit and relaunch while off, then turn it on: the same level must still return.
3. **Stepping**: `=` and `-` (defaults, rebindable) move the level by 10% between 0 and 500. Stepping enables the effect if it was off.
4. **Hold to repeat**: hold a step key. The level must keep moving at the operating system's repeat rate and stop at 0 or 500.
5. **Logging setting**: Options > Mods > Gamma Utils > Config, turn `Show chat messages` off. G and the step keys must keep working with no new chat lines. Turn it back on to restore feedback.
6. **Visual effect**: in a dark cave or at night, compare 500% with `Enabled` off. Terrain geometry and the lightmap must visibly brighten at 500%, not just distant fog. 500% should be brighter than 300%.
7. **Restart**: relaunch and confirm the mod still loads with no mixin error in `logs/latest.log`.

Record the launcher build and selected settings when reporting a brightness, input or rendering issue.

## Project map

```text
assets/gamma_utils_sunrise/lang/  Setting labels, tooltips and keybind names
docs/architecture.md              Hook design, gamma curve and verification notes
icon.png                          Launcher and registry icon (512x512)
page/gallery/                     Real in-game screenshots
src/lib.rs                        Settings, keys, chat feedback and the render scale
src/gamma.rs                      Pure percentage math and the brightness curve
src/mixins/brightness.rs          Native HEAD mixin writing Renderer.gamma
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit and pull request conventions.
