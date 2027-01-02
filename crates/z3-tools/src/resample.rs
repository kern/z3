//! Music at 44100 waves per second as music at 48000.

/// Both rates, divided by what they share.
const FROM: usize = 147;
const TO: usize = 160;
pub const CHANNELS: usize = 2;

/// How many waves before and after a place count for it.
const REACH: f64 = 127.277_343_75;
/// Up to which part of all tones the music is kept. The rest cannot be heard.
const KEPT: f64 = 0.965_728_58;
/// How steeply the weights fall to both sides: the form of a Kaiser window.
const STEEPNESS: f64 = 12.760_742;

/// The Bessel function that Kaiser windows are made with.
fn bessel(x: f64) -> f64 {
    const TERMS: u32 = 64;
    let mut term = 1.0;
    let more = (1..=TERMS).map(|number| {
        term *= (x / 2.0 / f64::from(number)).powi(2);
        term
    });
    1.0 + more.sum::<f64>()
}

/// How much a wave counts at some distance.
fn weight(distance: f64) -> f64 {
    let Some(window) = Some(1.0 - (distance / REACH).powi(2)).filter(|window| *window > 0.0) else {
        return 0.0;
    };
    let angle = std::f64::consts::PI * KEPT * distance;
    let wave = if angle == 0.0 {
        1.0
    } else {
        angle.sin() / angle
    };
    KEPT * wave * bessel(STEEPNESS * window.sqrt()) / bessel(STEEPNESS)
}

/// # Panics
///
/// Never: the reach is a small number.
pub fn resample(waves: &[[f32; CHANNELS]]) -> Vec<[f32; CHANNELS]> {
    let reach = REACH as usize + 1;
    // The places between two waves repeat, and so do the weights.
    let weights: Vec<Vec<f32>> = (0..TO)
        .map(|phase| {
            let after = phase as f64 / TO as f64;
            (0..=2 * reach)
                .map(|own| weight(own as f64 - reach as f64 - after) as f32)
                .collect()
        })
        .collect();
    let count = waves.len() * TO / FROM + 1;
    let at = |number: usize| {
        let (place, weights) = (number * FROM / TO, &weights[number * FROM % TO]);
        let mut sum = [0.0; CHANNELS];
        for (own, weight) in weights.iter().enumerate() {
            let wave = (place + own)
                .checked_sub(reach)
                .and_then(|own| waves.get(own));
            if let Some(wave) = wave {
                sum.iter_mut()
                    .zip(wave)
                    .for_each(|(sum, wave)| *sum += wave * weight);
            }
        }
        sum
    };
    (0..count).map(at).collect()
}

#[test]
fn a_tone_stays_as_it_is() {
    let tone =
        |place: usize, rate: f32| (place as f32 * 1000.0 * std::f32::consts::TAU / rate).sin();
    let waves: Vec<_> = (0..4410).map(|place| [tone(place, 44100.0), 0.0]).collect();
    let new = resample(&waves);
    assert_eq!(new.len(), 4801);
    for (place, [left, right]) in new.iter().enumerate().take(4600).skip(200) {
        assert!(
            (left - tone(place, 48000.0)).abs() < 0.001 && *right == 0.0,
            "{place}: {left}"
        );
    }
}
