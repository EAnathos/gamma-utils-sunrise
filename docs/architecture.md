# Architecture notes

## Scope and decisions

- Mod id: `gamma_utils_sunrise`. Mod side: `client`.
- Pinned Sunrise build: `94256510f74e6843754e0a93fd9e4da7e45b1056` (see `sunrise-mod.toml`).
- This is a clean-room Sunrise implementation of the behavior publicly documented for [Sjouwer/gamma-utils](https://github.com/Sjouwer/gamma-utils), whose license is LGPL-3.0. No original source code, icons, translations or data files are copied into this repository.
- The mod extends the vanilla brightness slider instead of replacing it: 100% is the player's own setting, 0% is black, and 500% is 7.5x the vanilla brightness.

## Why a native mixin

Checked against the pinned SDK with `cargo sunrise-mod hooks <term> --all` and the modding book:

- There is no `gamma`, `night_vision`, `nightvision` or `lightmap` hook in the pinned catalog.
- `ClientGraphicsOptions.brightness` is a read-only client options snapshot (`0..=1`). A mod cannot write vanilla gamma through the API.
- `compute_fog_color`, `render_fog` and `camera_submersion` are writable client hooks, but they only change fog colour and distance. Fog alone cannot brighten cave geometry or the lightmap.
- `register_render_pipelines` and `render_level_stage` allow custom drawing, but custom geometry does not retroactively change vanilla lightmap or gamma shading. Shader packs may own terrain and composite passes.

The pinned API therefore has no supported way to change the brightness of existing terrain. The mod carries one small native mixin instead. Upstream request [sunrise-org/sunrise#7962](https://github.com/sunrise-org/sunrise/issues/7962) asks for a writable client brightness/gamma multiplier; if it lands, the mixin can be removed.

The declaration in `sunrise-mod.toml` is:

```toml
[[native.mixin]]
id = "gamma"
target = "sunrise_client::game::render_tick::Game<'_>::tick_frame_visuals"
kind = "HEAD"
helper = "src/mixins/brightness.rs"
bindings = [{ name = "game", ty = "&mut Game<'_>", value = "&mut *self" }]
```

`src/mixins/brightness.rs` runs at the head of each visual tick and writes:

```rust
renderer.gamma = game.settings.gamma as f32 * mod_gamma_utils_sunrise::render_scale();
```

`game.settings.gamma` is the player's own vanilla slider; `render_scale()` is the mod's multiplier. At 100% the multiplier is 1.0, so the mixin leaves the player's brightness exactly as the game computed it. At 500% it is 7.5.

## State and hooks

| Piece | Responsibility |
| --- | --- |
| `src/lib.rs` | Settings, keybindings, chat feedback, enabled state, and publishing the multiplier. |
| `src/gamma.rs` | Pure clamping, stepping, transitions and the brightness curve. Unit-tested without the game. |
| `src/mixins/brightness.rs` | Native HEAD mixin that applies the multiplier to `Renderer.gamma`. |
| `assets/gamma_utils_sunrise/lang/en_us.json` | Setting labels, tooltips and keybind names. |
| `icon.png`, `page/gallery/` | Launcher icon and real in-game screenshots. |

### Settings

| Key | Kind | Default | Purpose |
| --- | --- | --- | --- |
| `gamma` | Range 0..500, step 1 | 500 | Brightness level applied while enabled. |
| `enabled` | Toggle | Off | Whether the mixin applies `gamma`. G toggles this. |
| `show_messages` | Toggle | On | Whether the mod writes chat feedback. |

### Brightness curve

`src/gamma.rs::brightness_scale` is linear up to vanilla and steeper above it:

```text
scale = percent / 100                              for percent <= 100
scale = 1 + (percent / 100 - 1) * 1.625            for percent > 100
```

So 100% = 1.0, 300% = 4.25, 500% = 7.5. The curve keeps 100% equal to vanilla while making the high end 50% stronger than a linear 5x at 500%.

### Toggle semantics

`G` flips the `enabled` setting. It does **not** overwrite `gamma`. Turning the effect off leaves the chosen level stored, and turning it back on applies the same level, including after a restart. Messages are only `Gamma ON` / `Gamma OFF`; the level is not repeated in toggle messages.

### Stepping and key repeat

The step keys change `gamma` by 10% and clamp to 0..500. Stepping also sets `enabled = true`, so the new level is visible immediately. The input hook accepts both `KeyAction::Press` and `KeyAction::Repeat`; holding a key therefore uses the operating system's repeat rate to climb faster. Toggle only reacts to `Press`, so a held G cannot flicker the state.

### Synchronisation points

- `client_tick_pre` syncs while the player is in a world, including values loaded from disk.
- `setting_changed` syncs when `gamma` or `enabled` changes in the settings UI.
- `step` and `toggle` publish immediately after writing their setting.
- The shared multiplier is a `static AtomicU32` holding `f32` bits. The mixin reads it on the game thread; the hooks write it from the client thread.

## In-game verification

Verified on the dedicated instance with only this mod installed, pinned to build `9425651`:

- The mixin loaded and patched `tick_frame_visuals` without loader or mixin errors in `latest.log`.
- In a cave with stored block light 0, the same view was captured at 500% and with the mod disabled. The final 7.5x gallery captures measure mean RGB 52.5 at 500% and 13.2 with the effect off in a centre crop, so the lightmap responds, not just fog.
- The final 7.5x curve was checked in the same cave and approved; 500% is visibly brighter than 300%, so the high end is not clamped.
- `G` produced `Gamma ON` / `Gamma OFF`; turning it back on restored the stored 500% level.
- Holding a step key or sending `Repeat` events stepped the level by 10% per repeat.
- Disabling `Show chat messages` suppressed all mod chat lines while the effect kept working.
- The settings page exposed `Gamma level: 500`, `Enabled: ON/OFF` and `Show chat messages: ON/OFF`.

The gallery images in `page/gallery/` are final 7.5x captures, resized to 1280x720 from the instance screenshots.

## Component boundaries

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Sunrise hook surface and player-facing state. |
| `src/gamma.rs` | Pure percentage math, clamping, stepping and the brightness curve. |
| `src/mixins/brightness.rs` | Native renderer patch. Keep it tiny; all policy belongs in `src/lib.rs`. |
| `assets/.../lang/en_us.json` | User-visible labels and tooltips. |
| `page/gallery/` | Real screenshots used by the registry page. |

## Known limits and tooling notes

- Brightness is applied to the renderer's gamma. A shader pack that replaces the terrain/composite passes may handle gamma differently; the mod has not been verified with shader packs.
- The mixin changes private renderer state, so a future Sunrise build that renames `Renderer.gamma` or `tick_frame_visuals` needs a matching mod update. The SDK pin in `sunrise-mod.toml` records the build this version was compiled against.

## Clean-room rule

The original project is LGPL-3.0, which Sunrise's clean-room policy treats as off-limits to read or copy. All code, text, names, colours, icon and screenshots here were written or produced independently from the public feature description. Do not paste original source, translations or assets into this repository.
