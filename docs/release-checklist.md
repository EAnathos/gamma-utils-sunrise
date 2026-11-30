# Release checklist

- [ ] Changes are reviewed and merged to `main` from a topic branch.
- [ ] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [ ] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed.
- [ ] `cargo test` passes.
- [ ] Run the in-game checks listed in [the development guide](development.md), including all reset paths.
- [ ] Confirm client/server installation behavior as documented in the README.
- [ ] Repository registered with the Sunrise registry and its pull request merged.
- [ ] Update version and release notes through Sunrise's release tooling.
- [ ] Verify icon, repository description, registry metadata and README links.
- [ ] Confirm the published package contains no local SDK or build artifacts.

The first public version is `0.1.0`. Hold `1.0.0` until the tracked issues and required in-game checks are resolved.
