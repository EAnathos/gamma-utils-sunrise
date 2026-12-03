# Release checklist

- [x] Changes are reviewed and merged to `main` from a topic branch.
- [x] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [x] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed, and the source scan reports the API surface it judged.
- [x] `cargo test` passes, including the pure brightness arithmetic in `src/gamma.rs`.
- [x] Feature hooks exist and the in-game checks listed in [the development guide](development.md) pass on the dedicated test instance, including the final 7.5x brightness comparison.
- [x] Confirm client-only installation behavior as documented in the README.
- [x] Confirm no original Java source, icon, translation or data file from the LGPL original was copied; `LICENSE` records only provenance.
- [x] `icon.png` is square, 512x512 and under 256 KiB.
- [x] Refresh the real screenshots under `page/gallery/` with the final 7.5x build.
- [x] Repository registered with the Sunrise registry and its pull request merged.
- [x] Update version and release notes through Sunrise's release tooling.
- [x] Verify repository description, registry metadata and README links (verified in the registry release PR).
- [x] Confirm the built package contains no local SDK or build artifacts.
- [x] First release `v0.1.0` published with signed `.smod` and page assets.
- [x] Registry release PR opened and all registry checks pass.
- [ ] Registry reviewer merges the first release PR, which lists the project in Discover.

The first public version, `0.1.0`, was released on 2026-12-03. Its registry release PR is open for review. Hold `1.0.0` until the tracked issues and required in-game checks are resolved.
