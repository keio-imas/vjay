use super::C;
pub(crate) fn lfo(c: &C<'_>, s: &mut [f64], out: &mut [f32]) {
    let p = c.parameters;
    s[0] = c.inputs[0].map_or_else(
        || (s[0] + c.delta * p[0] as f64).rem_euclid(1.0),
        |v| v.rem_euclid(1.0) as f64,
    );
    let phase = (s[0] as f32 + p[3]).rem_euclid(1.0);
    out.copy_from_slice(&[
        (phase * std::f32::consts::TAU).sin() * p[1] + p[2],
        (1.0 - 4.0 * (phase - 0.5).abs()) * p[1] + p[2],
        phase * p[1] + p[2],
        if phase < 0.5 { p[1] + p[2] } else { p[2] },
    ]);
}
// Shared kernel state: time of last tap, interval count, write cursor, BPM,
// initialized flag, eight intervals and a pending reset flag.
pub(crate) const TAP_CELLS: usize = 14;
pub(crate) fn tap(s: &mut [f64], seconds: f64) {
    if !seconds.is_finite() {
        return;
    }
    let interval = seconds - s[0];
    if s[4] != 0. && (0.2..=3.).contains(&interval) {
        let next = s[2] as usize;
        s[5 + next] = interval;
        s[2] = ((next + 1) % 8) as f64;
        s[1] = (s[1] + 1.).min(8.);
        let count = s[1] as usize;
        let mut sorted = [0.; 8];
        sorted[..count].copy_from_slice(&s[5..5 + count]);
        sorted[..count].sort_by(f64::total_cmp);
        s[3] = (60. / sorted[count / 2]).clamp(20., 300.);
    } else {
        // A late tap re-anchors the beat without losing the last good tempo.
        s[1] = 0.;
        s[2] = 0.;
    }
    s[0] = seconds;
    s[4] = 1.;
    s[13] = 1.;
}
fn bpm(s: &[f64], manual: f32, source: f32) -> f64 {
    if source < 0.5 && s[3] > 0. {
        s[3]
    } else {
        manual as f64
    }
}
pub(crate) fn tempo(c: &C<'_>, s: &mut [f64], out: &mut [f32]) {
    let (clock, s) = s.split_at_mut(TAP_CELLS);
    let trigger = c.inputs[0].unwrap_or_default() as f64;
    if trigger > 0. && s[1] <= 0. && clock[13] == 0. {
        tap(clock, c.seconds);
    }
    s[1] = trigger;
    let bpm = bpm(clock, c.parameters[0], c.parameters[2]);
    let hz = bpm / 60. * c.parameters[1].round() as f64;
    let reset = clock[13] != 0. || (c.parameters[3] > 0. && s[2] <= 0.) || c.host.trigger(c.node);
    clock[13] = 0.;
    s[2] = c.parameters[3] as f64;
    let next = if reset { 0. } else { s[0] + c.delta * hz };
    s[0] = next.fract();
    out.copy_from_slice(&[
        f32::from(reset || next >= 1.),
        s[0] as f32,
        bpm as f32,
        hz as f32,
    ]);
}

// The beat grid is anchored in media time, so it follows rate changes, pause and seeks.
pub(crate) fn clip_beat(c: &C<'_>, state: &mut [f64], o: &mut [f32]) {
    let (banks, edges) = state.split_at_mut(2 * TAP_CELLS);
    let start = usize::from(c.parameters[2] >= 0.5) * TAP_CELLS;
    let clock = &mut banks[start..start + TAP_CELLS];
    let [elapsed, mark, dj, align] =
        std::array::from_fn(|i| c.inputs[i].unwrap_or_default() as f64);
    if mark > 0. && edges[0] <= 0. {
        tap(clock, elapsed);
    }
    let detected = c.inputs[4].filter(|v| c.parameters[1] >= 1.5 && (20.0..=300.0).contains(v));
    let (bpm, anchor) = if let Some(rate) = detected {
        (rate as f64, c.inputs[5].unwrap_or_default() as f64)
    } else {
        let source = if c.parameters[1] >= 1.5 {
            0.
        } else {
            c.parameters[1]
        };
        (bpm(clock, c.parameters[0], source), clock[0])
    };
    let period = 60. / bpm;
    let phase = ((elapsed - anchor) / period).rem_euclid(1.);
    let jog = if align > 0. && edges[1] <= 0. && c.inputs[2].is_some() {
        ((dj - phase + 0.5).rem_euclid(1.) - 0.5) * period
    } else {
        0.
    };
    edges.copy_from_slice(&[mark, align]);
    o.copy_from_slice(&[bpm as f32, phase as f32, jog as f32]);
}
