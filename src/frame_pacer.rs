use std::time::{Duration, Instant};

/// Tail of each frame spent busy-waiting instead of sleeping. Sleep wakeups are
/// subject to scheduler latency (worst under CPU load), which shows up as
/// jitter in controller output; spinning the last slice keeps the thread
/// runnable across the deadline. Costs ~15% of one core at 1000 Hz.
const SPIN: Duration = Duration::from_micros(150);
/// A frame later than this is counted as "late" in the periodic stats.
const LATE_THRESHOLD: Duration = Duration::from_micros(500);
/// How often to print frame timing stats (only at log_level >= 1).
const STATS_INTERVAL: Duration = Duration::from_secs(1);

pub(crate) struct FramePacer {
    frame_dur: Duration,
    next_frame: Instant,
    stats_since: Instant,
    frames: u32,
    sum_late: Duration,
    max_late: Duration,
    late_frames: u32,
}

impl FramePacer {
    pub(crate) fn new(fps: f64) -> Self {
        let now = Instant::now();
        Self {
            frame_dur: Duration::from_secs_f64(1.0 / fps),
            next_frame: now,
            stats_since: now,
            frames: 0,
            sum_late: Duration::ZERO,
            max_late: Duration::ZERO,
            late_frames: 0,
        }
    }

    fn record(&mut self, late: Duration) {
        self.frames += 1;
        self.sum_late += late;
        if late > self.max_late {
            self.max_late = late;
        }
        if late > LATE_THRESHOLD {
            self.late_frames += 1;
        }
    }

    fn maybe_report(&mut self, now: Instant) {
        if now.duration_since(self.stats_since) < STATS_INTERVAL {
            return;
        }
        if self.frames > 0 {
            let avg = self.sum_late.as_micros() / u128::from(self.frames);
            crate::log_msg(
                1,
                &format!(
                    "frame timing: {} frames, avg {}µs late, max {}µs, {} over {}µs",
                    self.frames,
                    avg,
                    self.max_late.as_micros(),
                    self.late_frames,
                    LATE_THRESHOLD.as_micros(),
                ),
            );
        }
        self.frames = 0;
        self.sum_late = Duration::ZERO;
        self.max_late = Duration::ZERO;
        self.late_frames = 0;
        self.stats_since = now;
    }

    pub(crate) fn wait(&mut self) {
        let now = Instant::now();
        // fell far behind (stall/hiccup): resync to real time instead of
        // burst-running catch-up frames without sleeping
        if now.duration_since(self.next_frame) > self.frame_dur * 2 {
            self.record(now.saturating_duration_since(self.next_frame));
            self.next_frame = now;
        }
        self.next_frame += self.frame_dur;
        if let Some(remaining) = self.next_frame.checked_duration_since(now) {
            if remaining > SPIN {
                std::thread::sleep(remaining - SPIN);
            }
            // Spin the last slice so scheduler wakeup latency can't delay the
            // frame past its deadline (unless the thread is preempted outright).
            while Instant::now() < self.next_frame {
                std::hint::spin_loop();
            }
        }
        let now = Instant::now();
        self.record(now.saturating_duration_since(self.next_frame));
        self.maybe_report(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resyncs_after_long_stall() {
        let mut pacer = FramePacer::new(1000.0);
        // simulate a 50 ms stall: target is far in the past
        pacer.next_frame = Instant::now() - Duration::from_millis(50);
        pacer.wait();
        // next frame must be ~1 ms away, not still ~49 ms behind
        assert!(Instant::now().duration_since(pacer.next_frame) < Duration::from_millis(5));
    }

    #[test]
    fn keeps_drift_compensation_normally() {
        let mut pacer = FramePacer::new(1000.0);
        // slightly behind (< 2 frames of debt): must NOT resync, must catch up
        pacer.next_frame = Instant::now() - Duration::from_millis(1);
        pacer.wait();
        assert!(Instant::now().duration_since(pacer.next_frame) < Duration::from_millis(5));
    }

    #[test]
    fn spin_path_stays_on_schedule() {
        // 10 µs frames: shorter than the spin window, so no sleeping at all
        let mut pacer = FramePacer::new(100_000.0);
        let start = Instant::now();
        for _ in 0..100 {
            pacer.wait();
        }
        // ~1 ms of work total; generous bound so the test is not timing-flaky
        assert!(start.elapsed() < Duration::from_millis(100));
    }
}
