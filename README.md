# Sound Physics Remastered (Horizon Rust port)

A Rust port of [Sound Physics Remastered](https://github.com/henkelmax/Sound-Physics-Remastered) (henkelmax, GPL-3.0-only) for the Horizon client. Port repo: `Sparticle62ops/horizon-sound-physics-remastered`; master copy in `horizon-modport/ports/sound-physics-remastered`.

## Version 1.0.2
- Targets the signed Horizon Nightly `11cd443` (2026-12-06), with Mixins pin `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
- Horizon now provides the `play_sound` hook for changing sound volume or pitch. Adds a delayed, quieter, slightly lower-pitched repeat to positional sounds as a lightweight echo approximation. Horizon does not currently expose native reverb/DSP mixing, and this release does not yet detect cave boundaries, so echoes can also be heard outdoors.

## Status
- Slice 1: the pure sound physics (per-block sound materials, direct-path occlusion raymarching, distance falloff, raytraced reverb estimation). 10/10 tests, run from the package.
- Nothing calls the physics yet, so players see no effect. Horizon added the sound playback hook in [#11076](https://github.com/horizon-rust/horizon/pull/11076); the client glue is still pending, and reverb/DSP mixing is not exposed by the current API.
- World access for the raymarcher rides world snapshots (horizon-rust/horizon #10152).

## Notes
- This slice is a behavioral port of the physics math; it predates the campaign's exact-1:1 policy, and a 1:1 translation of upstream's physics classes is queued.
- Pinned to Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` and horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

## Licence
Upstream Sound Physics Remastered is GPL-3.0-only, Copyright (c) henkelmax. This port carries the upstream license and credit (see LICENSE).
