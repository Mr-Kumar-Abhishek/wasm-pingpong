#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use pingpong_core::{PaddleInput, PingPongMatch};

struct StateCell(UnsafeCell<PingPongMatch>);

// SAFETY: WebAssembly execution is single-threaded.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(PingPongMatch::new()));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_state<R>(f: impl FnOnce(&mut PingPongMatch) -> R) -> R {
    // SAFETY: Single-threaded WASM / synchronized unit test access.
    let state = unsafe { &mut *STATE.0.get() };
    f(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_init() {
    with_state(|s| *s = PingPongMatch::new());
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_step(p1_ay: f32, p1_btns: u32, p2_ay: f32, p2_btns: u32) {
    with_state(|s| {
        s.step(
            PaddleInput::from_bits(p1_ay, p1_btns),
            PaddleInput::from_bits(p2_ay, p2_btns),
        );
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn pp_ball_x() -> f32 {
    with_state(|s| s.ball_x)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_ball_y() -> f32 {
    with_state(|s| s.ball_y)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_ball_spin() -> f32 {
    with_state(|s| s.ball_spin)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_p1_y() -> f32 {
    with_state(|s| s.p1_y)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_p2_y() -> f32 {
    with_state(|s| s.p2_y)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_score_p1() -> u32 {
    with_state(|s| u32::from(s.score_p1))
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_score_p2() -> u32 {
    with_state(|s| u32::from(s.score_p2))
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_server() -> u32 {
    with_state(|s| u32::from(s.server))
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_rally() -> u32 {
    with_state(|s| u32::from(s.rally))
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_best_rally() -> u32 {
    with_state(|s| u32::from(s.best_rally))
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_phase() -> u32 {
    with_state(|s| s.phase as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn pp_winner() -> i32 {
    with_state(|s| i32::from(s.winner))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn wasm_ffi_boots_and_moves_both_paddles() {
        let _g = TEST_LOCK.lock().unwrap();
        pp_init();
        let y1 = pp_p1_y();
        let y2 = pp_p2_y();
        pp_step(-1.0, 0, 1.0, 0);
        assert!(pp_p1_y() < y1);
        assert!(pp_p2_y() > y2);
        assert_eq!(pp_server(), 1);
    }

    #[test]
    fn wasm_ffi_exposes_scores_rally_and_phase() {
        let _g = TEST_LOCK.lock().unwrap();
        pp_init();
        assert_eq!(pp_score_p1(), 0);
        assert_eq!(pp_score_p2(), 0);
        assert_eq!(pp_rally(), 0);
        assert_eq!(pp_winner(), -1);
    }
}
