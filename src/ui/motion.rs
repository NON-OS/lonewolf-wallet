// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Motion: the banner drawn in by scan lines, and a light that runs along a
//! track while the program waits on the chain. Only on a terminal with
//! colour; never in a pipe, never with `--json`, and never with
//! `LONEWOLF_STILL` set, for anyone who prefers a still screen.

use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

use super::style::{ash, colour_on, json, paint, Rgb, DIM, ICE, MOON};

/// Whether anything moves.
pub fn on() -> bool {
    colour_on()
        && !json()
        && std::io::stdout().is_terminal()
        && std::io::stderr().is_terminal()
        && std::env::var_os("LONEWOLF_STILL").is_none()
}

/// A short beat between two lines of a drawing; nothing when still.
pub fn beat(ms: u64) {
    if on() {
        let _ = std::io::stdout().flush();
        std::thread::sleep(Duration::from_millis(ms));
    }
}

const TRACK: usize = 14;
const FRAME: Duration = Duration::from_millis(70);

/// The colour of a track cell `behind` steps after the moving light.
fn trail(behind: usize) -> Rgb {
    match behind {
        0 => MOON,
        1 => ICE,
        2 => Rgb(176, 176, 176),
        3 => Rgb(120, 120, 120),
        _ => DIM,
    }
}

/// One frame of the track: a light that runs out and back, with a tail.
pub fn track(frame: usize) -> String {
    let lap = TRACK.saturating_mul(2).saturating_sub(2).max(1);
    let at = frame.checked_rem(lap).unwrap_or(0);
    let (head, forward) = if at < TRACK { (at, true) } else { (lap.saturating_sub(at), false) };
    (0..TRACK)
        .map(|x| {
            let behind = if forward { head.checked_sub(x) } else { x.checked_sub(head) };
            let glyph = if behind == Some(0) { "■" } else { "━" };
            paint(behind.map_or(DIM, trail), glyph)
        })
        .collect()
}

/// Waits `span`, the track running on stderr under the label. Without
/// motion this is a plain sleep: the caller still prints its own meter.
pub fn wait(label: &str, note: &str, span: Duration, frame: &mut usize) {
    if !on() {
        *frame = frame.wrapping_add(1);
        std::thread::sleep(span);
        return;
    }
    let start = Instant::now();
    while start.elapsed() < span {
        eprint!("\r\x1b[2K   {} {label:<20} {}", track(*frame), ash(note));
        let _ = std::io::stderr().flush();
        *frame = frame.wrapping_add(1);
        std::thread::sleep(FRAME.min(span.saturating_sub(start.elapsed())));
    }
}

/// Runs `work` on its own thread while the track runs under the label, and
/// gives back what it returns. Without motion it simply runs `work`.
pub fn during<T: Send>(label: &str, note: &str, work: impl FnOnce() -> T + Send) -> T {
    if !on() {
        return work();
    }
    std::thread::scope(|scope| {
        let job = scope.spawn(work);
        let mut frame = 0usize;
        while !job.is_finished() {
            eprint!("\r\x1b[2K   {} {label:<20} {}", track(frame), ash(note));
            let _ = std::io::stderr().flush();
            frame = frame.wrapping_add(1);
            std::thread::sleep(FRAME);
        }
        eprint!("\r\x1b[2K");
        job.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_track_keeps_its_length_at_every_frame() {
        for f in 0..100 {
            let plain: String = track(f).chars().filter(|c| matches!(c, '■' | '━')).collect();
            assert_eq!(plain.chars().count(), TRACK);
            assert_eq!(plain.matches('■').count(), 1);
        }
    }
}
