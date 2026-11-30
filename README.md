# Gamma Utils

An independent Sunrise implementation of the client-side gamma/brightness and night-vision utility: raise brightness beyond the vanilla slider, configure toggle and step values, and use keybinds instead of chat commands.

**Current status:** this is the initialized scaffold. The registry-ready feature port is still to come; see the status list below.

## Status

- [x] Sunrise manifest, Cargo crate and generated release workflow
- [x] Repository documentation and clean-room license
- [x] Pure brightness arithmetic with unit tests
- [ ] Settings and keybind registration
- [ ] Visual effect implementation
- [ ] Icon and in-game screenshot
- [ ] Registry registration and first release

## Multiplayer

This is a client-only mod. It does not need to be installed on a world or server, and server owners do not control its settings. Players should still follow the server's rules about client modifications and visual advantages.

## Original project and clean-room rule

The behavior is based on the public description of [Sjouwer/gamma-utils](https://github.com/Sjouwer/gamma-utils), which is licensed LGPL-3.0. Sunrise's clean-room rules treat LGPL projects as off-limits to read or copy, so this repository does **not** contain original Java source, icons, translations, data files or other copied material. Provenance is recorded in [LICENSE](LICENSE) and [docs/architecture.md](docs/architecture.md).

## Documentation

- [Development guide](docs/development.md)
- [Architecture notes](docs/architecture.md)
- [Release checklist](docs/release-checklist.md)
- [Contributing](CONTRIBUTING.md)

## Development

Build with `cargo sunrise-mod check` and `cargo sunrise-mod build`. The package will be written to `target/sunrise-mod/gamma_utils_sunrise.smod`. The mod is pinned to Sunrise build `94256510f74e6843754e0a93fd9e4da7e45b1056`; the tool fetches its SDK into the ignored `.sunrise/` folder.

The current `src/lib.rs` has no feature hooks yet. `src/gamma.rs` holds the pure percentage arithmetic that future hooks can call; run it with `cargo test`.

## License

Sunrise-specific code and documentation: [PolyForm Noncommercial License 1.0.0](LICENSE). Original project attribution is recorded there; no original copyrighted material is redistributed here.
