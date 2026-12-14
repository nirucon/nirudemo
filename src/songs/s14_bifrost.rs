//! "Bifröst": E minor, 140 BPM, the NIRUX signature tune and the music of
//! demo 1, "NIRUX - DEMO I - THE EPIC WM". An original piece in the style
//! of the C64 game music of the mid 1980s, written for exactly three voices
//! the way the SID has them:
//!
//! - voice 1, the lead: a pulse with a delayed vibrato and slides, which
//!   turns into a fast chord arpeggio in the build;
//! - voice 2, the bass: a bouncing pulse with octave jumps, and the bass
//!   drum on the same voice (a noise click switching to a falling pulse);
//! - voice 3, the chords: fast arpeggios through a sweeping resonant filter,
//!   and the snare on the same voice (noise, a falling pulse, noise), which
//!   breaks into the arpeggio on beats two and four.
//!
//! Every note is cut where the next note on its voice starts, so never more
//! than three notes sound at once.
//!
//! Structure (bars of 16 rows): intro (8), main theme (16), second theme
//! (16), a calmer bridge (16), a build that changes key (8), both themes
//! again a whole tone up in F sharp minor (32) and a coda that turns back
//! to E minor (8): 104 bars, about three minutes. It loops without a seam.

use super::*;

pub const BPM: f32 = 140.0;
/// Seconds per bar (four beats) and per row (a sixteenth note).
pub const BAR: f32 = 240.0 / BPM;
pub const ROW: f32 = BAR / 16.0;
/// Where the sections start, in bars.
pub const THEME_A: f32 = 8.0;
pub const THEME_B: f32 = 24.0;
pub const BRIDGE: f32 = 40.0;
pub const BUILD: f32 = 56.0;
pub const LIFT_A: f32 = 64.0;
pub const LIFT_B: f32 = 80.0;
pub const CODA: f32 = 96.0;
pub const BARS: f32 = 104.0;

/// The bars where the bass drum plays on rows 0 and 8 (and the snare on 4
/// and 12): the themes, both lifts and the coda, and the last half of the
/// build.
pub fn drums_in(bar: f32) -> bool {
    (THEME_A..BRIDGE).contains(&bar) || (BUILD + 4.0..CODA + 6.0).contains(&bar)
}

const LEAD: usize = 0;
const LEAD_SOFT: usize = 1;
const LEAD_ARP: usize = 2;
const BASS: usize = 3;
const KICK: usize = 4;
const BASS_LONG: usize = 5;
const ARP: usize = 6;
const ARP_SLOW: usize = 7;
const SNARE: usize = 8;

/// The three voices, each written on its own grid.
struct Voices {
    lead: Score,
    bass: Score,
    chords: Score,
}

impl Voices {
    fn marks(&self) -> [usize; 3] {
        [
            self.lead.notes.len(),
            self.bass.notes.len(),
            self.chords.notes.len(),
        ]
    }

    /// Move every note written since `marks` by `semitones` (drums stay).
    fn transpose(&mut self, marks: [usize; 3], semitones: f32) {
        for (score, from) in [&mut self.lead, &mut self.bass, &mut self.chords]
            .into_iter()
            .zip(marks)
        {
            for n in &mut score.notes[from..] {
                if n.inst == KICK || n.inst == SNARE {
                    continue;
                }
                n.midi += semitones;
                if let Some(f) = n.slide_from.as_mut() {
                    *f += semitones;
                }
            }
        }
    }
}

/// A lead phrase of exactly `bars` bars (checked, so a slip in the
/// notation cannot shift the rest of the song).
fn phrase(s: &mut Score, inst: usize, bar: f32, bars: f32, text: &str) {
    let rows: f32 = text
        .split_whitespace()
        .filter(|t| *t != "|")
        .map(|t| t.split_once(':').unwrap().1.parse::<f32>().unwrap())
        .sum();
    assert_eq!(rows, bars * 16.0, "a phrase at bar {bar} has {rows} rows");
    s.line(inst, bar, text, 1.0);
}

/// One bar of the chord voice: `chord` (two chords split by `/` take half
/// a bar each) as fast arpeggios, broken by the snare on rows 4 and 12
/// when `drums`.
fn chord_bar(s: &mut Score, inst: usize, bar: f32, chord: &str, drums: bool, vel: f32) {
    let halves: Vec<&str> = chord.split('/').collect();
    let mut starts = vec![0usize];
    if drums {
        starts.extend([4, 6, 12, 14]);
    }
    if halves.len() > 1 {
        starts.push(8);
    }
    starts.sort_unstable();
    starts.dedup();
    for (i, &row) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(16);
        if drums && (row == 4 || row == 12) {
            s.note(SNARE, bar, row as f32, 108.0, 1.4, 1.0);
            continue;
        }
        let p = pitches(halves[(row / 8).min(halves.len() - 1)]);
        let mut arp: Vec<f32> = p.iter().map(|x| x - p[0]).collect();
        arp.push(12.0);
        let n = s.note(inst, bar, row as f32, p[0], (end - row) as f32, vel);
        n.arp = arp;
    }
}

/// One bar of bouncing bass on `root` (or `root/root2`, half a bar each),
/// with the bass drum on rows 0 and 8 when `drums`. `pattern` as in
/// [`Score::bass`], one character per row.
fn bass_bar(s: &mut Score, bar: f32, root: &str, drums: bool, pattern: &str) {
    let roots: Vec<f32> = root.split('/').map(|r| pitch(r).unwrap()).collect();
    for (row, c) in pattern.chars().filter(|c| !c.is_whitespace()).enumerate() {
        if drums && (row == 0 || row == 8) {
            s.note(KICK, bar, row as f32, 64.0, 1.5, 1.0);
            continue;
        }
        let offset = match c {
            '0' => 0.0,
            'o' => 12.0,
            '5' => 7.0,
            _ => continue,
        };
        let r = roots[(row / 8).min(roots.len() - 1)];
        let vel = if row % 4 == 0 { 1.0 } else { 0.8 };
        s.note(BASS, bar, row as f32, r + offset, 0.8, vel);
    }
}

/// Chords as (arpeggio, bass root).
type Changes<'a> = [(&'a str, &'a str)];

const EM: (&str, &str) = ("e4 g4 b4", "e2");
const C: (&str, &str) = ("c4 e4 g4", "c2");
const D: (&str, &str) = ("d4 f#4 a4", "d2");
const B7: (&str, &str) = ("b3 d#4 f#4 a4", "b1");
const B: (&str, &str) = ("b3 d#4 f#4", "b1");
const AM: (&str, &str) = ("a3 c4 e4", "a1");
const G: (&str, &str) = ("g3 b3 d4", "g1");
const C_D: (&str, &str) = ("c4 e4 g4/d4 f#4 a4", "c2/d2");

const A_CHANGES: [(&str, &str); 16] = [EM, C, D, B7, EM, AM, C_D, B, EM, C, AM, B7, EM, C, B, EM];
const B_CHANGES: [(&str, &str); 16] = [AM, D, G, EM, C, AM, B, B, AM, D, G, EM, C, D, B, B];
const BRIDGE_CHANGES: [(&str, &str); 8] = [C, G, AM, EM, C, G, D, B];

const BOUNCE: &str = "0.o0 o0o0 0.o0 o5o0";

fn backing(v: &mut Voices, bar: f32, changes: &Changes, drums: bool) {
    for (i, (chord, root)) in changes.iter().enumerate() {
        let b = bar + i as f32;
        chord_bar(&mut v.chords, ARP, b, chord, drums, 1.0);
        bass_bar(&mut v.bass, b, root, drums, BOUNCE);
    }
}

/// A snare fill over the last half of `bar` on the chord voice, in place
/// of its arpeggio there.
fn fill(v: &mut Voices, bar: f32, rows: &[f32]) {
    // The arpeggio holds until the fill starts (the cut does that).
    let from = v.chords.at(bar, 8.0) - 1e-4;
    v.chords.notes.retain(|n| n.t < from);
    for (k, &row) in rows.iter().enumerate() {
        let vel = 0.7 + 0.3 * k as f32 / rows.len() as f32;
        v.chords.note(SNARE, bar, row, 108.0, 0.9, vel);
    }
}

fn theme_a(v: &mut Voices, bar: f32, key: f32) {
    let marks = v.marks();
    backing(v, bar, &A_CHANGES, true);
    phrase(
        &mut v.lead,
        LEAD,
        bar,
        8.0,
        "e5:6 g5:2 b5:4 a5:2 g5:2 | ~c6:8 b5:2 a5:2 g5:4 | f#5:4 a5:4 d6!:6 c6:2 | b5:12 a5:2 f#5:2 |
         e5:4 b4:2 e5:2 g5:4 f#5:2 e5:2 | a5:6 c6:2 ~e6:8 | e6:4 c6:4 a5:4 d6:4 | ~d#6:8 b5:4 f#5:4",
    );
    phrase(
        &mut v.lead,
        LEAD,
        bar + 8.0,
        8.0,
        "g5:2 a5:2 b5:4 e6!:6 d6:2 | c6:4 b5:4 ~g5:8 | a5:4 c6:4 e6:4 a6:4 | ~f#6:10 d#6:2 b5:4 |
         e6:6 d6:2 b5:4 g5:4 | c6:6 b5:2 a5:4 e5:4 | f#5:4 a5:4 ~d#6:8 | e6!:16",
    );
    fill(v, bar + 15.0, &[8.0, 10.0, 12.0, 13.0, 14.0, 15.0]);
    v.transpose(marks, key);
}

fn theme_b(v: &mut Voices, bar: f32, key: f32, last_fill: bool) {
    let marks = v.marks();
    backing(v, bar, &B_CHANGES, true);
    let head = "a5:2 a5:2 c6:2 a5:2 e6:4 c6:4 | d6:2 d6:2 f#6:2 d6:2 a6!:4 f#6:4 | g6:6 f#6:2 e6:2 d6:2 b5:4 | ~e6:12 r:4 |";
    phrase(
        &mut v.lead,
        LEAD,
        bar,
        8.0,
        &format!(
            "{head} c6:2 e6:2 g6:4 e6:2 c6:2 g5:4 | a5:2 c6:2 e6:4 a6:6 g6:2 | f#6:4 d#6:4 b5:4 a5:4 | ~b5:16"
        ),
    );
    phrase(
        &mut v.lead,
        LEAD,
        bar + 8.0,
        8.0,
        &format!(
            "{head} g6:4 e6:4 c6:4 e6:4 | f#6:4 d6:4 a5:4 d6:4 | d#6:4 f#6:4 b6!:8 | ~a6:4 g6:4 f#6:4 d#6:4"
        ),
    );
    if last_fill {
        fill(v, bar + 15.0, &[8.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0]);
    }
    v.transpose(marks, key);
}

fn bridge(v: &mut Voices, bar: f32) {
    for pass in 0..2 {
        for (i, (chord, root)) in BRIDGE_CHANGES.iter().enumerate() {
            let b = bar + (pass * 8 + i) as f32;
            let p = pitches(chord);
            let mut arp: Vec<f32> = p.iter().map(|x| x - p[0]).collect();
            arp.push(12.0);
            for half in 0..2 {
                let n = v
                    .chords
                    .note(ARP_SLOW, b, half as f32 * 8.0, p[0], 8.0, 0.9);
                n.arp = arp.clone();
            }
            let r = pitch(root).unwrap();
            v.bass.note(BASS_LONG, b, 0.0, r, 7.0, 1.0);
            v.bass.note(BASS_LONG, b, 8.0, r + 12.0, 7.0, 0.8);
        }
    }
    phrase(
        &mut v.lead,
        LEAD_SOFT,
        bar,
        8.0,
        "b5:16 | ~d6:8 c6:8 | e6:16 | ~b5:12 g5:4 | c6:16 | ~d6:8 b5:8 | a5:8 f#5:8 | ~b5:16",
    );
    phrase(
        &mut v.lead,
        LEAD_SOFT,
        bar + 8.0,
        8.0,
        "e6:16 | ~g6:8 f#6:8 | e6:16 | ~d6:12 b5:4 | c6:8 e6:8 | ~d6:8 b5:8 | a5:8 d6:8 | ~f#6:16",
    );
}

/// Eight bars in F sharp minor that carry the key change: the lead turns
/// into a chord arpeggio, the drums come back, a snare roll, a rising slide.
fn build(v: &mut Voices, bar: f32) {
    let changes: [(&str, &str); 8] = [
        ("d4 f#4 a4", "d2"),
        ("e4 g#4 b4", "e2"),
        ("f#4 a4 c#5", "f#2"),
        ("f#4 a4 c#5", "f#2"),
        ("d4 f#4 a4", "d2"),
        ("e4 g#4 b4", "e2"),
        ("c#4 e#4 g#4", "c#2"),
        ("c#4 e#4 g#4", "c#2"),
    ];
    for (i, (chord, root)) in changes.iter().enumerate() {
        let b = bar + i as f32;
        let drums = drums_in(b);
        if i < 6 {
            chord_bar(&mut v.chords, ARP, b, chord, drums, 1.0);
        }
        let pattern = if i < 4 { "0o0o 0o0o 0o0o 0o0o" } else { BOUNCE };
        bass_bar(&mut v.bass, b, root, drums, pattern);
        if i < 6 {
            // The lead plays the chord an octave up, as one fast arpeggio.
            let p = pitches(chord);
            let arp: Vec<f32> = p.iter().map(|x| x - p[0]).chain([12.0]).collect();
            for half in 0..2 {
                let n = v
                    .lead
                    .note(LEAD_ARP, b, half as f32 * 8.0, p[0] + 12.0, 8.0, 1.0);
                n.arp = arp.clone();
            }
        }
    }
    // The snare roll: every other row, then every row.
    for b in 6..8 {
        let every = if b == 6 { 2 } else { 1 };
        for row in (0..16).step_by(every) {
            let vel = 0.55 + 0.45 * (((b - 6) * 16 + row) as f32 / 32.0);
            v.chords
                .note(SNARE, bar + b as f32, row as f32, 108.0, 0.9, vel);
        }
    }
    phrase(
        &mut v.lead,
        LEAD,
        bar + 6.0,
        2.0,
        "g#5:8 ~c#6:8 | ~e#6:8 ~g#6!:8",
    );
}

/// The coda in F sharp minor, turning to B major: the dominant of E minor,
/// where the loop begins again.
fn coda(v: &mut Voices, bar: f32) {
    let changes: [(&str, &str); 8] = [
        ("f#4 a4 c#5", "f#2"),
        ("d4 f#4 a4", "d2"),
        ("e4 g#4 b4", "e2"),
        ("f#4 a4 c#5", "f#2"),
        ("d4 f#4 a4", "d2"),
        ("e4 g#4 b4", "e2"),
        B,
        B,
    ];
    for (i, (chord, root)) in changes.iter().enumerate() {
        let b = bar + i as f32;
        let drums = drums_in(b);
        chord_bar(&mut v.chords, ARP, b, chord, drums, 1.0);
        bass_bar(&mut v.bass, b, root, drums, BOUNCE);
    }
    phrase(
        &mut v.lead,
        LEAD,
        bar,
        8.0,
        "f#5:4 a5:4 c#6:8 | d6:6 c#6:2 a5:8 | b5:4 g#5:4 e5:8 | f#5:16 |
         a5:4 d6:4 f#6!:8 | ~e6:8 d6:4 c#6:4 | d#6:6 c#6:2 b5:8 | ~f#5:12 r:4",
    );
}

fn intro(v: &mut Voices) {
    // The chords alone through a closed filter, then the bass, then a
    // first glimpse of the lead.
    for (i, (chord, root)) in [EM, C, D, B, EM, C, D, B].iter().enumerate() {
        let b = i as f32;
        chord_bar(&mut v.chords, ARP, b, chord, false, 1.0);
        if i >= 4 {
            bass_bar(&mut v.bass, b, root, false, BOUNCE);
        }
    }
    phrase(
        &mut v.lead,
        LEAD_SOFT,
        4.0,
        4.0,
        "e5:16 | ~g5:16 | f#5:16 | ~d#5:12 b4:4",
    );
}

/// Every note of a voice stops where the next one starts; the last one
/// stops where the first one starts again in the loop.
fn monophonic(notes: &mut [Note], length: f32) {
    notes.sort_by(|a, b| a.t.total_cmp(&b.t));
    let first = notes.first().map(|n| n.t).unwrap_or(0.0);
    let count = notes.len();
    for i in 0..count {
        let next = if i + 1 < count {
            notes[i + 1].t
        } else {
            length + first
        };
        notes[i].cut = Some((next - notes[i].t).max(0.0));
    }
}

pub fn song() -> Song {
    let length = BARS * BAR;
    // A rate that fits the loop a whole number of times, so the pulse
    // width is the same where the file ends and where it starts again.
    let looping = |hz: f32| (hz * length).round() / length;
    let opening = sweep(
        BAR,
        &[
            (0.0, 0.3),
            (8.0, 1.0),
            (23.0, 1.25),
            (24.0, 0.8),
            (39.0, 1.3),
            (40.0, 0.45),
            (52.0, 0.6),
            (56.0, 0.5),
            (63.5, 1.6),
            (64.0, 1.2),
            (80.0, 1.5),
            (96.0, 1.1),
            (104.0, 0.3),
        ],
    );
    let auto: Auto = Arc::new(move |t| opening(t.rem_euclid(length)));
    let lead = Inst {
        wave: Wave::Pulse,
        attack: 0.004,
        decay: 0.25,
        sustain: 0.7,
        release: 0.12,
        pw: 0.42,
        pwm_depth: 0.18,
        pwm_rate: looping(0.9),
        filter: Filter::Low,
        cutoff: 2600.0,
        cutoff_env: 1500.0,
        res: 0.2,
        vib_delay: 0.22,
        vib_depth: 0.32,
        vib_rate: 6.2,
        vol: 0.2,
        pan: 0.12,
        send: 0.3,
        ..Inst::default()
    };
    let lead_soft = Inst {
        attack: 0.03,
        sustain: 0.8,
        release: 0.35,
        pw: 0.25,
        cutoff: 1700.0,
        vib_delay: 0.35,
        vib_depth: 0.38,
        vib_rate: 5.2,
        vol: 0.16,
        send: 0.45,
        ..lead.clone()
    };
    let lead_arp = Inst {
        pw: 0.3,
        vib_depth: 0.0,
        arp_rate: 50.0,
        cutoff: 2200.0,
        vol: 0.12,
        ..lead.clone()
    };
    let bass = Inst {
        wave: Wave::Pulse,
        attack: 0.002,
        decay: 0.12,
        sustain: 0.45,
        release: 0.04,
        pw: 0.5,
        pwm_depth: 0.22,
        pwm_rate: looping(0.37),
        filter: Filter::Low,
        cutoff: 380.0,
        cutoff_env: 1300.0,
        res: 0.5,
        vol: 0.27,
        pan: -0.05,
        send: 0.05,
        ..Inst::default()
    };
    let kick = Inst {
        wave: Wave::Pulse,
        attack: 0.001,
        decay: 0.16,
        sustain: 0.0,
        release: 0.02,
        pw: 0.5,
        drop: 30.0,
        drop_time: 0.03,
        table: &[(0.007, Wave::Noise, 30.0)],
        vol: 0.5,
        send: 0.05,
        ..Inst::default()
    };
    let bass_long = Inst {
        decay: 0.6,
        sustain: 0.6,
        release: 0.2,
        cutoff: 300.0,
        cutoff_env: 600.0,
        vol: 0.2,
        ..bass.clone()
    };
    let arp = Inst {
        wave: Wave::Pulse,
        attack: 0.002,
        decay: 0.3,
        sustain: 0.5,
        release: 0.05,
        pw: 0.3,
        pwm_depth: 0.2,
        pwm_rate: looping(0.45),
        filter: Filter::Low,
        cutoff: 1100.0,
        cutoff_env: 900.0,
        res: 0.6,
        arp_rate: 50.0,
        auto: auto.clone(),
        vol: 0.12,
        pan: -0.2,
        send: 0.25,
        ..Inst::default()
    };
    let arp_slow = Inst {
        arp_rate: 50.0 / 3.0,
        decay: 0.6,
        sustain: 0.6,
        release: 0.2,
        vol: 0.11,
        send: 0.4,
        ..arp.clone()
    };
    let snare = Inst {
        wave: Wave::Noise,
        attack: 0.001,
        decay: 0.16,
        sustain: 0.0,
        release: 0.03,
        drop: 14.0,
        drop_time: 0.04,
        table: &[(0.004, Wave::Noise, 0.0), (0.03, Wave::Pulse, -40.0)],
        vol: 0.3,
        pan: -0.1,
        send: 0.2,
        ..Inst::default()
    };
    let insts = vec![
        lead, lead_soft, lead_arp, bass, kick, bass_long, arp, arp_slow, snare,
    ];

    let mut v = Voices {
        lead: Score::new(BPM, 4),
        bass: Score::new(BPM, 4),
        chords: Score::new(BPM, 4),
    };
    intro(&mut v);
    theme_a(&mut v, THEME_A, 0.0);
    theme_b(&mut v, THEME_B, 0.0, false);
    bridge(&mut v, BRIDGE);
    build(&mut v, BUILD);
    theme_a(&mut v, LIFT_A, 2.0);
    theme_b(&mut v, LIFT_B, 2.0, true);
    coda(&mut v, CODA);

    let mut notes = Vec::new();
    for mut voice in [v.lead.notes, v.bass.notes, v.chords.notes] {
        monophonic(&mut voice, length);
        notes.extend(voice);
    }
    Song {
        number: 14,
        key: "bifrost",
        title: "Bifröst",
        about: "E minor, 140 BPM: the NIRUX signature tune, three SID voices, a key change up for the lift",
        insts,
        notes,
        length,
        delay: ROW * 3.0,
        credit: None,
        looped: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_voices_never_overlap() {
        let s = song();
        assert!((s.length - 104.0 * BAR).abs() < 1e-3);
        // Group the notes by voice: the lead instruments, the bass and
        // drum, the chords and snare.
        let voice = |inst: usize| match inst {
            LEAD | LEAD_SOFT | LEAD_ARP => 0,
            BASS | KICK | BASS_LONG => 1,
            _ => 2,
        };
        for k in 0..3 {
            let mut notes: Vec<&Note> = s.notes.iter().filter(|n| voice(n.inst) == k).collect();
            notes.sort_by(|a, b| a.t.total_cmp(&b.t));
            assert!(!notes.is_empty());
            for w in notes.windows(2) {
                let end = w[0].t + w[0].cut.expect("every note is cut");
                assert!(end <= w[1].t + 1e-4, "voice {k} overlaps at {}", w[0].t);
            }
        }
        assert!(s.notes.iter().all(|n| n.t >= 0.0 && n.t < s.length));
    }

    #[test]
    fn the_drums_play_in_the_themes_and_rest_in_the_bridge() {
        assert!(!drums_in(0.0) && drums_in(THEME_A) && !drums_in(BRIDGE + 1.0));
        assert!(drums_in(LIFT_A) && !drums_in(BARS - 1.0));
        let s = song();
        let in_bridge = s.notes.iter().filter(|n| {
            (n.inst == KICK || n.inst == SNARE) && (BRIDGE * BAR..BUILD * BAR).contains(&n.t)
        });
        assert_eq!(in_bridge.count(), 0);
    }
}
