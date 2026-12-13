//! Lightweight cave echo approximation for Horizon's client sound API.

use mod_api::{ClientHost, Hooks, PlaySoundEvent, SoundPlay};
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct State {
    echoes: Vec<SoundPlay>,
    replaying: Vec<(String, [i64; 3])>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();
fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State::default()))
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn play_sound(&self, _: &dyn mod_api::LoopContext, event: &mut PlaySoundEvent<'_>) {
        if !event.starting {
            return;
        }
        let Some(sound) = event.sound.as_mut() else {
            return;
        };
        // Keep UI and looping audio clean. A short, quieter repeat provides a
        // simple early-reflection effect using Horizon's supported sound API.
        if sound.relative || sound.looping || sound.volume <= 0.0 {
            return;
        }
        let key = (
            sound.identifier.clone(),
            sound.position.map(|v| (v * 4.0).round() as i64),
        );
        let Ok(mut state) = state().lock() else { return };
        if let Some(index) = state.replaying.iter().position(|k| *k == key) {
            state.replaying.swap_remove(index);
            return;
        }
        let mut echo = sound.clone();
        echo.volume *= 0.32;
        echo.pitch *= 0.94;
        echo.looping = false;
        echo.delay = 0;
        state.echoes.push(echo);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        let echoes = {
            let Ok(mut state) = state().lock() else { return };
            let echoes = std::mem::take(&mut state.echoes);
            state.replaying.extend(echoes.iter().map(|s| (
                s.identifier.clone(),
                s.position.map(|v| (v * 4.0).round() as i64),
            )));
            echoes
        };
        for echo in echoes {
            let _ = host.play_local_sound(&echo, 3);
        }
    }
}
