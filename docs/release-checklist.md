# Release checklist

- [ ] Changes are reviewed and merged to `main` from a topic branch.
- [ ] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [ ] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed.
- [ ] `cargo test` passes, including the pure brightness arithmetic in `src/gamma.rs`.
- [ ] Feature hooks exist and the in-game checks listed in [the development guide](development.md) pass.
- [ ] Confirm client-only installation behavior as documented in the README.
- [ ] Confirm no original Java source, icon, translation or data file from the LGPL original was copied; `LICENSE` records only provenance.
- [ ] `icon.png` is square, at most 512x512 and 256 KiB, and at least one real screenshot exists under `page/gallery/`.
- [ ] Repository registered with the Sunrise registry and its pull request merged.
- [ ] Update version and release notes through Sunrise's release tooling.
- [ ] Verify repository description, registry metadata and README links.
- [ ] Confirm the published package contains no local SDK or build artifacts.

The first public version will be `0.1.0`. Hold `1.0.0` until the tracked issues and required in-game checks are resolved.
