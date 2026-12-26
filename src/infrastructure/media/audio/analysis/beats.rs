//! Estimate the dominant constant beat grid in the first two minutes of audio.
const HZ: f32 = 200.;
const MIN: usize = 70;
const MAX: usize = 200;

pub(super) fn estimate(onsets: &[f32]) -> (f32, f32, f32) {
    let empty = (0., 0., 0.);
    if onsets.len() < 4 * HZ as usize {
        return empty;
    }

    // Remove sustained background, soften transients over +/-10 ms, then
    // compute each lag once. Fractional-period candidates reuse this table.
    let mut x = Vec::with_capacity(onsets.len());
    let mut baseline = 0.;
    for &v in onsets {
        baseline += (v - baseline) * 0.05;
        x.push((v - 1.4 * baseline).max(0.));
    }
    let pulses: Vec<_> = x
        .windows(5)
        .map(|w| w[0] + 2. * w[1] + 3. * w[2] + 2. * w[3] + w[4])
        .collect();
    let norm: f32 = pulses.iter().map(|v| v * v).sum();
    if norm < 0.01 {
        return empty;
    }
    let mut ac = vec![0.; (60. * HZ / MIN as f32 * 8.).ceil() as usize + 2];
    for lag in 1..ac.len().min(pulses.len()) {
        let (a, b) = (&pulses[..pulses.len() - lag], &pulses[lag..]);
        let mut sum = [0.; 4];
        for (left, right) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
            for i in 0..4 {
                sum[i] += left[i] * right[i];
            }
        }
        ac[lag] = sum.iter().sum::<f32>() / norm;
    }
    let mut best = 0.;
    let mut bpm = 0.;
    for step in MIN * 10..=MAX * 10 {
        let candidate = step as f32 / 10.;
        let period = HZ * 60. / candidate;
        let mut score = 0.;
        let mut total = 0.;
        for beat in 1..=8 {
            let lag = period * beat as f32;
            if lag >= pulses.len() as f32 * 0.8 {
                break;
            }
            let i = lag as usize;
            let strength = ac[i] + lag.fract() * (ac[i + 1] - ac[i]);
            let weight = 1. / (beat as f32).sqrt();
            score += strength * weight;
            total += weight;
        }
        score /= total;
        if score > best {
            best = score;
            bpm = candidate;
        }
    }
    if best < 0.10 {
        return empty;
    }

    // Fold the onset times into one beat and pick the strongest phase.
    let period = HZ * 60. / bpm;
    let mut bins = [0.; 128];
    for (i, &v) in x.iter().enumerate() {
        let bin = ((i as f32 / period).fract() * 128.).round() as usize % 128;
        bins[bin] += v;
    }
    let phase = (0..128)
        .map(|i| {
            let strength = (0..7)
                .map(|j| bins[(i + j + 125) % 128] * (4. - (j as f32 - 3.).abs()))
                .sum::<f32>();
            (i, strength)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap()
        .0;
    (bpm, phase as f32 / 128. * period / HZ, best.min(1.))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measures_fractional_grids_and_rejects_silence() {
        assert_eq!(estimate(&[0.; 2000]), (0., 0., 0.));
        for bpm in [86., 120., 128.5, 150., 174.] {
            let mut x = vec![0.; 6000];
            for beat in 0..100 {
                let t = (25. + beat as f32 * HZ * 60. / bpm).round() as usize;
                if t >= x.len() {
                    break;
                }
                x[t] = 1.;
            }
            let (value, offset, confidence) = estimate(&x);
            assert!((value - bpm).abs() < 0.35, "{value} for {bpm}");
            assert!((offset - 0.125).abs() < 0.02, "{offset} for {bpm}");
            assert!(confidence > 0.5);
        }
    }
}
