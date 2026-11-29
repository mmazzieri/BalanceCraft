//! Drawing without a graphics card: when the window is drawn by the processor, it is drawn less often.
//!
//! The flag is set once, when the window opens on a processor adapter. With a graphics card nothing changes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static SOFTWARE: AtomicBool = AtomicBool::new(false);

/// Whether the window is drawn by the processor.
pub fn is_software() -> bool {
    SOFTWARE.load(Ordering::Relaxed)
}

pub fn set_software(software: bool) {
    SOFTWARE.store(software, Ordering::Relaxed);
}

/// The shortest wait before a timed repaint while drawing by the processor.
pub const SOFTWARE_MIN_WAIT: Duration = Duration::from_millis(250);

/// The wait before a timed repaint: never under [`SOFTWARE_MIN_WAIT`] while drawing by the processor.
pub fn capped(wanted: Duration, software: bool) -> Duration {
    if software { wanted.max(SOFTWARE_MIN_WAIT) } else { wanted }
}

/// Asks for a repaint after `wanted`, or later while drawing by the processor.
pub fn repaint_after(ctx: &egui::Context, wanted: Duration) {
    ctx.request_repaint_after(capped(wanted, is_software()));
}

/// The wait before the next pass when nothing happens on screen.
///
/// Those passes only serve the timers of `tick`: the write of the shared file one second after the
/// last edit, the check for changes made elsewhere every three seconds, and the end of the undo bar
/// after eight. Nothing on screen counts seconds. With a graphics card the window wakes every
/// second, as before. Drawn by the processor it wakes every two seconds: the check for changes
/// comes about one second later and the undo bar goes about two seconds later, which nobody waits
/// for. While an edit waits to be written it still wakes every second, so the write is not delayed.
pub fn idle_wait(software: bool, save_pending: bool) -> Duration {
    let wanted = if software && !save_pending { Duration::from_secs(2) } else { Duration::from_secs(1) };
    capped(wanted, software)
}

/// The time of egui's animations: none while drawing by the processor (the app has no motion setting of its own).
pub fn animation_time(software: bool, usual: f32) -> f32 {
    if software { 0.0 } else { usual }
}

#[cfg(test)]
mod tests {
    use super::{SOFTWARE_MIN_WAIT, animation_time, capped, idle_wait};
    use std::time::Duration;

    #[test]
    fn software_drawing_waits_longer_before_the_next_timed_repaint_and_has_no_animation_time() {
        let ms = Duration::from_millis;
        for wanted in [ms(0), ms(50), ms(249), ms(250), ms(1000)] {
            assert_eq!(capped(wanted, false), wanted);
            assert!(capped(wanted, true) >= SOFTWARE_MIN_WAIT);
            assert!(capped(wanted, true) >= wanted);
        }
        assert!(capped(ms(0), true) > capped(ms(0), false));
        assert!(animation_time(false, 0.2) > 0.0);
        assert!(animation_time(true, 0.2) == 0.0);
    }

    #[test]
    fn software_drawing_wakes_less_often_when_idle_but_not_while_an_edit_waits_to_be_written() {
        let gpu = idle_wait(false, false);
        assert_eq!(idle_wait(false, true), gpu);
        assert!(idle_wait(true, false) > gpu);
        assert!(idle_wait(true, true) <= gpu);
        assert!(idle_wait(true, true) >= SOFTWARE_MIN_WAIT);
    }
}
