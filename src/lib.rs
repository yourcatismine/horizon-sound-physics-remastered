//! Sound Physics Remastered for Horizon: slice 1, the pure sound physics
//! (per-block materials, direct-path occlusion raymarching, raytraced reverb
//! estimation). A Rust port of [Sound Physics Remastered]
//! (https://github.com/henkelmax/Sound-Physics-Remastered), henkelmax,
//! GPL-3.0-only. Nothing calls the physics yet: Horizon now has a `play_sound`
//! hook (#11076), but this slice does not wire it to the physics. World access
//! for the raymarcher rides client world snapshots (#10152).

pub mod runtime;

use mod_api::Hooks;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
