//! Pitch-preserving playback-rate changes for PCM voices (SOLA — synchronized
//! overlap-add time-stretch).
//!
//! The voice's decoded file is fully in memory, so a rate change with pitch
//! preserved is a time-stretch: output grains are verbatim windows of the
//! input, spaced `rate` apart in input time per output hop. No resampling of
//! the grain contents happens, so the pitch is untouched while duration scales
//! by `1 / rate`. When `rate == 1` the shifter is bypassed entirely.

/// Hann window of length `grain` (precomputed per shifter, reused per grain).
fn hann(i: usize, grain: usize) -> f32 {
    if grain <= 1 {
        return 1.0;
    }
    0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / grain as f32).cos()
}

/// Grain length / hop for the shifter, in source frames (≈43 ms @48 kHz).
pub(crate) const SOLA_GRAIN: usize = 2048;
pub(crate) const SOLA_HOP: usize = SOLA_GRAIN / 4;

/// Linear-interpolated read of an interleaved channel at fractional frame
/// `pos` (`input` holds `stride` samples per frame, this channel at `offset`).
fn interp(input: &[f32], pos: f64, stride: usize, offset: usize) -> f32 {
    let frames = input.len() / stride.max(1);
    if frames == 0 {
        return 0.0;
    }
    let i = (pos as usize).min(frames - 1);
    let frac = (pos - i as f64) as f32;
    let a = input[i * stride + offset];
    let b = input.get((i + 1) * stride + offset).copied().unwrap_or(a);
    a + (b - a) * frac
}

/// WSOLA search radius around the predicted grain start (input frames).
const SOLA_SEARCH: i64 = 128;

/// Pick the input start for a new grain at `g_out`, predicted `pred`, by
/// maximizing the normalized cross-correlation with the previous grain over
/// their output overlap region.
fn align_grain(input: &[f32], prev_out: usize, prev_in: f64, g_out: usize, pred: f64, grain: usize, hop: usize, stride: usize, offset: usize) -> f64 {
    let overlap = grain - hop; // output frames shared with the previous grain
    if overlap <= 0 || g_out <= prev_out {
        return pred;
    }
    // Previous grain's input position at output frame o: prev_in + (o - prev_out).
    let ref_base = prev_in + (g_out - prev_out) as f64;
    let mut best_delta = 0i64;
    let mut best_score = f64::NEG_INFINITY;
    let mut delta = -SOLA_SEARCH;
    while delta <= SOLA_SEARCH {
        let cand = pred + delta as f64;
        let mut score = 0.0;
        let mut norm = 0.0;
        let mut m = 0;
        while m < overlap {
            let a = interp(input, ref_base + m as f64, stride, offset);
            let b = interp(input, cand + m as f64, stride, offset);
            score += f64::from(a) * f64::from(b);
            norm += f64::from(b) * f64::from(b);
            m += 1;
        }
        let score = if norm > 1e-9 { score / norm.sqrt() } else { 0.0 };
        if score > best_score {
            best_score = score;
            best_delta = delta;
        }
        delta += 1;
    }
    pred + best_delta as f64
}

/// Cross-block state for one shifter (one voice channel).
#[derive(Debug, Clone)]
pub struct SolaState {
    /// Absolute output frame index of the next block's first frame.
    next_block_out: usize,
    /// Absolute output frame index at which the next new grain starts.
    next_grain_out: usize,
    /// Input frame position at which the next new grain starts.
    analysis: f64,
    /// Grains that may still overlap the current block: (out_start, in_start).
    pending: std::collections::VecDeque<(usize, f64)>,
    /// Accumulation / window-sum buffers, sized to the largest block seen.
    acc: Vec<f32>,
    wsum: Vec<f32>,
}

impl SolaState {
    pub fn new(_grain: usize) -> Self {
        Self {
            next_block_out: 0,
            next_grain_out: 0,
            analysis: 0.0,
            pending: std::collections::VecDeque::new(),
            acc: Vec::new(),
            wsum: Vec::new(),
        }
    }

    /// Render `frames` output frames of one channel of interleaved `input`
    /// (`stride` samples per frame, channel at `offset`) into `out`.
    /// `input_pos` is the input position corresponding to output frame 0 of
    /// this block; `rate` is input frames advanced per output frame
    /// (source-rate ratio already applied by the caller).
    pub fn render_block(&mut self, input: &[f32], out: &mut [f32], input_pos: f64, rate: f64, grain: usize, hop: usize) {
        self.render_block_strided(input, out, input_pos, rate, grain, hop, 1, 0)
    }

    /// Strided variant for interleaved multi-channel buffers.
    pub fn render_block_strided(&mut self, input: &[f32], out: &mut [f32], input_pos: f64, rate: f64, grain: usize, hop: usize, stride: usize, offset: usize) {
        let frames = out.len();
        if self.acc.len() < frames {
            self.acc.resize(frames, 0.0);
            self.wsum.resize(frames, 0.0);
        }
        let acc = &mut self.acc[..frames];
        let wsum = &mut self.wsum[..frames];
        acc.fill(0.0);
        wsum.fill(0.0);

        let block_start = self.next_block_out;
        let block_end = block_start + frames;

        // Emit new grains up to the end of this block. Each new grain's input
        // start is phase-aligned (WSOLA) against the previous grain within
        // +/- SOLA_SEARCH of the predicted position, so overlapping grains
        // crossfade in phase and the pitch stays clean at any rate.
        while self.next_grain_out < block_end {
            let mut g_in = self.analysis;
            if let Some(&(_, prev_in)) = self.pending.back() {
                let prev_out = self.next_grain_out - hop;
                g_in = align_grain(input, prev_out, prev_in, self.next_grain_out, g_in, grain, hop, stride, offset);
            }
            self.pending.push_back((self.next_grain_out, g_in));
            self.next_grain_out += hop;
            self.analysis += hop as f64 * rate;
        }
        // Drop grains that no longer reach into this block.
        while self.pending.front().is_some_and(|(g_out, _)| g_out + grain <= block_start) {
            self.pending.pop_front();
        }
        // Accumulate every pending grain's window over the block intersection.
        for &(g_out, g_in) in &self.pending {
            let from = g_out.max(block_start);
            let to = (g_out + grain).min(block_end);
            for o in from..to {
                let i = o - g_out;
                let w = hann(i, grain);
                let idx = o - block_start;
                acc[idx] += w * interp(input, g_in + i as f64, stride, offset);
                wsum[idx] += w;
            }
        }

        // Normalize; where the window sum is still ramping in (stream start),
        // fall back to plain interpolation so the head is not attenuated.
        for m in 0..frames {
            out[m] = if wsum[m] > 0.5 {
                acc[m] / wsum[m]
            } else {
                interp(input, input_pos + m as f64 * rate, stride, offset)
            };
        }
        self.next_block_out = block_end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48_000.0;

    fn sine(freq: f64, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|i| (2.0 * std::f64::consts::PI * freq * i as f64 / SR).sin() as f32)
            .collect()
    }

    /// Goertzel magnitude at `freq` over `samples`.
    fn goertzel(samples: &[f32], freq: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * freq / SR;
        let (s1, s2) = (0.0, 0.0);
        let (mut s1, mut s2) = (s1, s2);
        let coeff = 2.0 * w.cos();
        for &x in samples {
            let s0 = f64::from(x) + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        (s1 * s1 + s2 * s2 - coeff * s1 * s2).sqrt() / samples.len() as f64
    }

    fn estimate_freq(samples: &[f32], lo: f64, hi: f64) -> f64 {
        let steps = 200;
        let mut best = (0.0, 0.0);
        for k in 0..=steps {
            let f = lo + (hi - lo) * k as f64 / steps as f64;
            let m = goertzel(samples, f);
            if m > best.1 {
                best = (f, m);
            }
        }
        best.0
    }

    #[test]
    fn rate_two_preserves_pitch_and_halves_duration() {
        let input = sine(440.0, SR as usize); // 1 s of 440 Hz
        let grain = 2048;
        let hop = grain / 4;
        let mut state = SolaState::new(grain);
        let mut out = Vec::new();
        let block = 512;
        let mut produced = 0;
        while produced < input.len() / 2 + 4096 {
            let mut buf = vec![0.0f32; block];
            let input_pos = state.analysis.max(0.0);
            state.render_block(&input, &mut buf, input_pos, 2.0, grain, hop);
            out.extend_from_slice(&buf);
            produced += block;
            if state.analysis > input.len() as f64 {
                break;
            }
        }
        // Duration ≈ half.
        assert!(out.len() >= input.len() / 2 - 4096 && out.len() <= input.len() / 2 + 8192 + 4096);
        // Pitch ≈ 440 Hz, not 880.
        let mid = &out[out.len() / 4..out.len() * 3 / 4];
        let f = estimate_freq(mid, 300.0, 600.0);
        assert!((f - 440.0).abs() < 6.0, "estimated {f} Hz, expected ~440");
    }

    #[test]
    fn rate_one_is_near_identity() {
        let input = sine(440.0, 4800);
        let grain = 1024;
        let hop = grain / 4;
        let mut state = SolaState::new(grain);
        let mut out = vec![0.0f32; 4800];
        state.render_block(&input, &mut out, 0.0, 1.0, grain, hop);
        // Skip the ramp-in region; interior should match the input closely.
        let err: f64 = out[grain..]
            .iter()
            .zip(&input[grain..])
            .map(|(a, b)| (f64::from(*a) - f64::from(*b)).abs())
            .sum::<f64>()
            / (out.len() - grain) as f64;
        assert!(err < 0.02, "mean abs error {err}");
    }

    #[test]
    fn half_rate_preserves_pitch_and_doubles_duration() {
        let input = sine(300.0, SR as usize / 2);
        let grain = 2048;
        let hop = grain / 4;
        let mut state = SolaState::new(grain);
        let mut out = Vec::new();
        let block = 512;
        while state.analysis < input.len() as f64 {
            let mut buf = vec![0.0f32; block];
            let pos = state.analysis;
            state.render_block(&input, &mut buf, pos, 0.5, grain, hop);
            out.extend_from_slice(&buf);
        }
        let mid = &out[out.len() / 4..out.len() * 3 / 4];
        let f = estimate_freq(mid, 200.0, 400.0);
        assert!((f - 300.0).abs() < 6.0, "estimated {f} Hz, expected ~300");
    }
}
