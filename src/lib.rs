//! Native Sunrise scaffold for Gamma Utils.
//!
//! Feature hooks are intentionally absent in this initialization commit. The pinned SDK
//! has no gamma or night-vision write hook; see `docs/architecture.md` before implementing
//! the visual side of the port.

pub mod gamma;

use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {}
