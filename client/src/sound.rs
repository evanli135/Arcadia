//! Sound. Every effect and the music are made here from sine waves and
//! noise, so there are no audio files to ship.
//!
//! Playing them needs macroquad's audio feature, which brings in a few more
//! crates and, on Linux, the ALSA development library. So it is off unless
//! the game is built with `--features sound`. Without it this module still
//! makes the same waves, which the tests check, and plays nothing.
#![cfg_attr(not(feature = "sound"), allow(dead_code))]
use hill_game::tale::Cue;

const RATE: u32 = 22_050;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fx {
    Swing,
    Hurt,
    Fell,
    Coin,
    Sow,
    Reap,
    Bite,
    Splash,
    Speak,
    Danger,
    Won,
    Ending,
}

pub const ALL: [Fx; 12] = [
    Fx::Swing,
    Fx::Hurt,
    Fx::Fell,
    Fx::Coin,
    Fx::Sow,
    Fx::Reap,
    Fx::Bite,
    Fx::Splash,
    Fx::Speak,
    Fx::Danger,
    Fx::Won,
    Fx::Ending,
];

/// The sound a spoken line comes with.
pub fn for_cue(cue: Cue) -> Fx {
    use Cue::*;
    match cue {
        FirstSale | Sale | Driven | Herded | SeedBought | NewSeed | SwordBought | ArmorBought => {
            Fx::Coin
        }
        Sown | GoldSown | BuiltScarecrow | BuiltStore | BuiltShrine | GateShut | GateOpened
        | GateMended | Ore => Fx::Sow,
        Reaped | GoldReaped | Ripe | GoldRipe => Fx::Reap,
        Bite => Fx::Bite,
        Cast | Caught | TooSoon | GotAway => Fx::Splash,
        Wolf | Boar | Crab | Battering | GateBroke | Taken | Trampled | Fed => Fx::Danger,
        Fell => Fx::Fell,
        WonRiver | WonWoods | WonHills | WonFallow | HephForged => Fx::Won,
        Ending => Fx::Ending,
        _ => Fx::Speak,
    }
}

/// A cheap repeatable noise in -1 to 1.
fn noise(i: u32) -> f32 {
    let x = i.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let x = (x >> ((x >> 28) + 4) ^ x).wrapping_mul(277_803_737);
    ((x >> 22 ^ x) & 0xffff) as f32 / 32_768. - 1.
}

/// One plucked note: a sine with a soft second harmonic that dies away.
fn pluck(out: &mut [f32], start: f32, pitch: f32, long: f32, loud: f32) {
    let first = (start * RATE as f32) as usize;
    for i in 0..(long * RATE as f32) as usize {
        let Some(slot) = out.get_mut(first + i) else {
            break;
        };
        let t = i as f32 / RATE as f32;
        let turn = std::f32::consts::TAU * pitch * t;
        let fade = (-t * 5. / long).exp() * (t * 200.).min(1.);
        *slot += (turn.sin() + 0.3 * (2. * turn).sin()) * fade * loud;
    }
}

fn samples(fx: Fx) -> Vec<f32> {
    let secs = match fx {
        Fx::Swing | Fx::Bite | Fx::Speak => 0.22,
        Fx::Ending => 2.6,
        Fx::Fell | Fx::Won | Fx::Danger => 1.0,
        _ => 0.45,
    };
    let mut out = vec![0.; (secs * RATE as f32) as usize];
    let n = out.len() as f32;
    match fx {
        // Rushing air: noise that swells and fades.
        Fx::Swing | Fx::Splash => {
            let mut held = 0.;
            for (i, s) in out.iter_mut().enumerate() {
                let t = i as f32 / n;
                held += (noise(i as u32) - held) * if fx == Fx::Swing { 0.5 } else { 0.15 };
                *s = held * (t * std::f32::consts::PI).sin() * 0.7;
            }
        }
        Fx::Hurt => {
            pluck(&mut out, 0., 110., 0.4, 0.8);
            pluck(&mut out, 0., 82., 0.4, 0.5);
        }
        Fx::Fell => [330., 262., 196., 131.]
            .iter()
            .enumerate()
            .for_each(|(k, p)| {
                pluck(&mut out, k as f32 * 0.2, *p, 0.5, 0.5);
            }),
        Fx::Coin => {
            pluck(&mut out, 0., 988., 0.2, 0.4);
            pluck(&mut out, 0.09, 1319., 0.35, 0.4);
        }
        Fx::Sow => pluck(&mut out, 0., 196., 0.4, 0.6),
        Fx::Reap => {
            pluck(&mut out, 0., 392., 0.25, 0.45);
            pluck(&mut out, 0.1, 523., 0.3, 0.45);
        }
        Fx::Bite => pluck(&mut out, 0., 1175., 0.2, 0.5),
        Fx::Speak => pluck(&mut out, 0., 440., 0.2, 0.25),
        Fx::Danger => {
            for k in 0..3 {
                pluck(&mut out, k as f32 * 0.28, 147., 0.3, 0.45);
                pluck(&mut out, k as f32 * 0.28, 156., 0.3, 0.3);
            }
        }
        Fx::Won => [392., 494., 587., 784.]
            .iter()
            .enumerate()
            .for_each(|(k, p)| {
                pluck(&mut out, k as f32 * 0.14, *p, 0.5, 0.4);
            }),
        Fx::Ending => [294., 370., 440., 587., 740., 880.]
            .iter()
            .enumerate()
            .for_each(|(k, p)| {
                pluck(&mut out, k as f32 * 0.3, *p, 1.1, 0.35);
            }),
    }
    out
}

/// A slow tune for a lyre in the Dorian mode on D, with a drone under it.
/// Thirty-two beats, made to loop.
fn tune() -> Vec<f32> {
    const BEAT: f32 = 0.56;
    // Steps of D Dorian above the D below middle C.
    let step = |k: i32| {
        let scale = [0, 2, 3, 5, 7, 9, 10];
        let (octave, degree) = (k.div_euclid(7), k.rem_euclid(7) as usize);
        146.83 * 2f32.powf((octave * 12 + scale[degree]) as f32 / 12.)
    };
    let melody = [
        7, 9, 11, 9, 8, 7, 4, -1, 7, 9, 11, 12, 11, 9, 8, -1, 4, 5, 7, 9, 8, 7, 5, -1, 4, 7, 5, 4,
        2, 1, 0, -1,
    ];
    let mut out = vec![0.; (melody.len() as f32 * BEAT * RATE as f32) as usize];
    for (beat, note) in melody.iter().enumerate() {
        let at = beat as f32 * BEAT;
        if *note >= 0 {
            pluck(&mut out, at, step(*note), BEAT * 1.9, 0.22);
        }
        if beat % 4 == 0 {
            pluck(&mut out, at, step(0) / 2., BEAT * 3.8, 0.2);
            pluck(&mut out, at, step(4) / 2., BEAT * 3.8, 0.12);
        }
    }
    out
}

/// A 16-bit mono WAV file holding `wave`.
fn wav(wave: &[f32]) -> Vec<u8> {
    let bytes = wave.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in wave {
        out.extend(((s.clamp(-1., 1.) * 32_000.) as i16).to_le_bytes());
    }
    out
}

/// Notices when the story says something new, so each line sounds once.
#[derive(Default)]
pub struct Ear {
    last: Option<(Cue, u32)>,
}

impl Ear {
    /// `heard` is the line being spoken and the ticks it has left.
    pub fn hear(&mut self, heard: Option<(Cue, u32)>) -> Option<Fx> {
        let new = match (self.last, heard) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some((was, left)), Some((now, more))) => was != now || more > left,
        };
        self.last = heard;
        heard.filter(|_| new).map(|h| for_cue(h.0))
    }
}

#[cfg(feature = "sound")]
pub struct Sounds(Vec<macroquad::audio::Sound>);
#[cfg(not(feature = "sound"))]
pub struct Sounds;

#[cfg(feature = "sound")]
impl Sounds {
    /// Makes every sound and starts the music.
    pub async fn start() -> Self {
        use macroquad::audio::{PlaySoundParams, load_sound_from_bytes, play_sound};
        let mut made = vec![];
        for fx in ALL {
            made.extend(load_sound_from_bytes(&wav(&samples(fx))).await.ok());
        }
        if let Ok(music) = load_sound_from_bytes(&wav(&tune())).await {
            play_sound(
                &music,
                PlaySoundParams {
                    looped: true,
                    volume: 0.35,
                },
            );
            made.push(music);
        }
        Self(made)
    }
    pub fn play(&self, fx: Fx) {
        if let Some(sound) = self.0.get(fx as usize) {
            macroquad::audio::play_sound_once(sound);
        }
    }
}

#[cfg(not(feature = "sound"))]
impl Sounds {
    pub async fn start() -> Self {
        Self
    }
    pub fn play(&self, _: Fx) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_none_clips() {
        let mut waves: Vec<(String, Vec<f32>)> = ALL
            .iter()
            .map(|fx| (format!("{fx:?}"), samples(*fx)))
            .collect();
        waves.push(("the tune".into(), tune()));
        for (name, wave) in waves {
            let peak = wave.iter().fold(0f32, |m, s| m.max(s.abs()));
            assert!((0.15..=1.0).contains(&peak), "{name} peaks at {peak}");
            assert!(wave.iter().all(|s| s.is_finite()), "{name}");
            // It ends quietly, so it does not click when it stops or loops.
            let tail = &wave[wave.len() - 200..];
            assert!(tail.iter().all(|s| s.abs() < 0.12), "{name} ends loud");
        }
    }

    #[test]
    fn the_wave_file_has_a_true_header() {
        let file = wav(&[0., 0.5, -0.5, 2.]);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(&file[8..16], b"WAVEfmt ");
        assert_eq!(
            u32::from_le_bytes(file[4..8].try_into().unwrap()) as usize,
            file.len() - 8
        );
        assert_eq!(u32::from_le_bytes(file[40..44].try_into().unwrap()), 8);
        assert_eq!(file.len(), 44 + 8);
        // Too loud is held at full, not wrapped round.
        assert_eq!(i16::from_le_bytes(file[50..52].try_into().unwrap()), 32_000);
    }

    #[test]
    fn a_line_sounds_once_and_again_only_when_said_again() {
        let mut ear = Ear::default();
        assert_eq!(ear.hear(None), None);
        assert_eq!(ear.hear(Some((Cue::Sale, 540))), Some(Fx::Coin));
        assert_eq!(ear.hear(Some((Cue::Sale, 539))), None);
        assert_eq!(ear.hear(Some((Cue::Sale, 540))), Some(Fx::Coin));
        assert_eq!(ear.hear(Some((Cue::Wolf, 540))), Some(Fx::Danger));
        assert_eq!(ear.hear(None), None);
        // Every line in the story has a sound.
        for cue in hill_game::tale::CUES {
            for_cue(cue);
        }
    }
}
