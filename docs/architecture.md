# Architecture notes

## Scope and decisions

- Mod id: `gamma_utils_sunrise`. Mod side: `client`.
- Pinned Sunrise build: `94256510f74e6843754e0a93fd9e4da7e45b1056` (see `sunrise-mod.toml`).
- This is a clean-room Sunrise implementation of the behavior publicly documented for [Sjouwer/gamma-utils](https://github.com/Sjouwer/gamma-utils), whose license is LGPL-3.0. No original source code, icons, translations or data files are copied into this repository.
- The initialization commit contains only the Sunrise scaffold, documentation and pure brightness arithmetic. There are no feature hooks yet: the README status list is authoritative.
- The original was a Fabric client mod built from mixins, Cloth Config, Mod Menu, Sodium compatibility and client commands. None of those dependencies transfer to a Sunrise native mod; settings, keybinds, client commands and hooks must be used instead.

## Verified SDK behavior

Checked against the pinned SDK with `cargo sunrise-mod hooks <term> --all` and the modding book:

- There is no `gamma`, `night_vision`, `nightvision` or `lightmap` hook in the pinned catalog.
- `ClientGraphicsOptions.brightness` is a read-only client options snapshot (`0..=1`). A mod cannot write vanilla gamma through the API.
- `compute_fog_color`, `render_fog` and `camera_submersion` are writable client hooks. Fog colour components and distances must be finite and in the documented ranges; invalid requests are discarded as a whole.
- `LivingRef::effect_blend_factor` only reads effect blending on the client. `LivingRef::add_effect` and the mob-effect lifecycle hooks are server-side, so a client-only mod cannot grant vanilla night vision.
- Key mappings, mod settings, client commands and local chat lines are registered through `mod_api`. Command literals allow lowercase letters, digits, `_` and `-`, not `:`, so the original's optional namespaced command prefix has no direct equivalent.
- `register_render_pipelines` and `render_level_stage` allow custom drawing, but custom geometry does not retroactively change vanilla lightmap/gamma shading. Shader packs may own terrain and composite passes.

Authoritative sources: `/home/eanathos/Documents/Github/sunrise-src/docs/modding/src/how-to/mod-settings.md`, `how-to/client/input.md`, `how-to/client/client-effects.md`, `how-to/client/render-pipelines.md`, and the generated hook notes in the pinned SDK.

**Consequence:** full visual parity is not a simple translation. Before writing hooks, choose and document an approach: fog-only brightness, an additive render overlay, or a supported native mixin patch if the pinned surface allows one. Do not claim original parity until that approach is verified in-game.

## Component boundaries

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Sunrise hook surface. Empty in the initialization commit. |
| `src/gamma.rs` | Pure percentage clamping, stepping, toggling and transition interpolation. Unit-tested without the game. |
| `assets/gamma_utils_sunrise/lang/en_us.json` | Planned settings labels and keybind names. Not created until the hooks that use them exist. |
| `page/` | Registry screenshots, added before release. |

Keep percentage math and state transitions in plain Rust functions. Sunrise event and host calls, when added, belong at the edge in `src/lib.rs` or small focused modules. Handle client disconnect, level unload and world change as explicit reset paths.

## Known checks before release

- Confirm the chosen visual approach against the pinned SDK and in-game screenshots.
- Confirm that all registered settings, key mappings and commands have matching language keys.
- Add a square `icon.png` and at least one real screenshot under `page/gallery/`.
- Re-read the clean-room rule before adding any behavior, text or asset inspired by the original.
