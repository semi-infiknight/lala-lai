//! Shared frame clock for multi-projector shows.
//!
//! When `LALA_LAI_OUTPUT_FPS` is set, every output's render loop presents on
//! the same process-wide grid instead of each output keeping its own phase —
//! paired projectors stay frame-locked instead of drifting against each
//! other's vsync.  Unset (0) means uncapped: each output presents on its own
//! vsync, exactly as before.  The decision is pure ([`presents_on_tick`]) so
//! simulated multi-output rigs can be tested without a GPU.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Grid period in µs; 0 = uncapped.
static PERIOD_US: AtomicU64 = AtomicU64::new(0);
static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Set the shared present grid (called once from the render loop's FPS knob).
pub fn configure(period: Option<Duration>) {
    PERIOD_US.store(period.map_or(0, |p| p.as_micros() as u64), Ordering::Relaxed);
}

/// The shared grid period, if configured.
pub fn period() -> Option<Duration> {
    match PERIOD_US.load(Ordering::Relaxed) {
        0 => None,
        us => Some(Duration::from_micros(us)),
    }
}

/// Microseconds since the process-wide clock epoch — the render loop's
/// `last_present` bookkeeping unit.
pub fn clock_now_us() -> u64 {
    EPOCH.get_or_init(Instant::now).elapsed().as_micros() as u64
}

/// Pure decision: given the shared grid `period_us` (0 = uncapped), should an
/// output that last presented at `last_us` present at `now_us`?  True when the
/// grid has advanced past the tick the output last presented on — so two
/// outputs woken at different phases of the same tick both wait, and both
/// present on the next tick.
pub(crate) fn presents_on_tick(now_us: u64, last_us: u64, period_us: u64) -> bool {
    if period_us == 0 {
        return true;
    }
    now_us / period_us > last_us / period_us
}

/// Live wrapper around [`presents_on_tick`] using the process clock.
pub fn should_present(last_present_us: u64) -> bool {
    presents_on_tick(clock_now_us(), last_present_us, PERIOD_US.load(Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uncapped_grid_presents_every_wake() {
        assert!(presents_on_tick(0, 0, 0));
        assert!(presents_on_tick(1, 0, 0));
        assert!(presents_on_tick(999_999, 999_998, 0));
    }

    #[test]
    fn two_simulated_outputs_stay_frame_locked_on_the_shared_grid() {
        // 30 fps grid ≈ 33 333 µs.  Output A presents at tick 300 (t=10 000 000).
        let period = 33_333;
        let a_last = 10_000_000;
        assert_eq!(a_last / period, 300);
        // Output B wakes 5 ms later, inside the same tick: it must wait.
        assert!(!presents_on_tick(10_005_000, 10_000_000, period));
        // A also waits — same tick.
        assert!(!presents_on_tick(10_020_000, a_last, period));
        // The grid advances: both present on the next tick.
        assert!(presents_on_tick(10_033_334, a_last, period));
        assert!(presents_on_tick(10_033_334, 10_005_000, period));
        // A presents at the new tick; B (woken later in the same tick) waits again.
        let a_new = 10_033_334;
        assert!(!presents_on_tick(10_040_000, a_new, period));
        assert!(presents_on_tick(10_066_667, a_new, period));
    }

    #[test]
    fn configure_round_trips_the_period() {
        configure(Some(Duration::from_micros(33_333)));
        assert_eq!(period(), Some(Duration::from_micros(33_333)));
        configure(None);
        assert_eq!(period(), None);
    }
}
