//! "O helga natt": Adolphe Adam's Cantique de Noël (1847, public domain),
//! the Christmas song that Jussi Björling made his own on Swedish radio,
//! arranged for NIRUX in the sound of the C64 SID. E flat major, 12/8 at 54
//! dotted quarters a minute, played twice and looped: the last E flat chord
//! rests a bar and the quiet triplets of the start begin again.
//!
//! Three voices like the SID. The first time is quiet, like a radio late at
//! night: a soft triangle bass on every dotted half, Adam's broken triplet
//! chords on a filtered pulse, and the melody on a triangle with a delayed
//! vibrato, as a tenor would sing it. The second time the chords become one
//! shimmering arpeggio, the melody moves to a warmer filtered pulse, and the
//! low-pass filter opens for "Fall on your knees" and closes again for the
//! loop. An echo of the melody and the dark ping-pong delay add a little
//! space. The notes are read from the score (the verse, the refrain and the
//! last "O night divine"); nothing comes from a recording, a MIDI file or
//! another chiptune version.

use super::*;

/// Score::new takes quarter notes a minute and makes a row a sixteenth: 81
/// gives an eighth of two rows and a dotted quarter of six at 54 a minute.
const BPM: f32 = 81.0;
/// Six quarter notes a bar: 12/8, 24 rows.
const BEATS: usize = 6;
/// Bars in one time through: an introduction bar, the song and a last bar.
pub(crate) const PASS_BARS: usize = 27;
pub(crate) const BARS: usize = 2 * PASS_BARS;

pub(crate) const BASS: usize = 0;
pub(crate) const BROKEN: usize = 1;
pub(crate) const ARP: usize = 2;
pub(crate) const LEAD: usize = 3;
pub(crate) const PULSE_LEAD: usize = 4;
pub(crate) const ECHO: usize = 5;

/// The harmony, two chords a bar (one per dotted half): the bass note and
/// four notes above it, low to high.
const HARMONY: [[(&str, &str); 2]; PASS_BARS] = [
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    [("eb2", "g3 bb3 eb4 g4"), ("ab2", "ab3 c4 eb4 ab4")],
    [("eb2", "g3 bb3 eb4 g4"), ("g2", "g3 bb3 eb4 g4")],
    [("bb2", "g3 bb3 eb4 g4"), ("bb2", "ab3 bb3 d4 f4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    [("eb2", "g3 bb3 eb4 g4"), ("ab2", "ab3 c4 eb4 ab4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 c#4 g4")],
    [("d2", "g3 bb3 d4 g4"), ("d2", "a3 c4 d4 f#4")],
    [("g2", "g3 bb3 d4 g4"), ("g2", "g3 bb3 d4 g4")],
    [("d2", "ab3 bb3 d4 f4"), ("d2", "ab3 bb3 d4 f4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    [("d2", "ab3 bb3 d4 f4"), ("d2", "ab3 bb3 d4 f4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
    // "Fall on your knees": C minor.
    [("c2", "g3 c4 eb4 g4"), ("g2", "g3 c4 eb4 g4")],
    [("g2", "g3 bb3 d4 g4"), ("f2", "g3 bb3 d4 g4")],
    [("f2", "ab3 c4 f4 ab4"), ("c2", "ab3 c4 f4 ab4")],
    [("c2", "g3 c4 eb4 g4"), ("c2", "g3 c4 eb4 g4")],
    [("bb2", "g3 bb3 eb4 g4"), ("ab2", "f3 bb3 d4 f4")],
    [("g2", "g3 bb3 eb4 g4"), ("ab2", "ab3 c4 eb4 ab4")],
    [("bb2", "g3 bb3 eb4 g4"), ("bb2", "ab3 bb3 d4 f4")],
    [("eb2", "g3 bb3 eb4 g4"), ("bb2", "g3 bb3 eb4 g4")],
    [("bb2", "f3 bb3 d4 f4"), ("ab2", "f3 bb3 d4 f4")],
    [("g2", "g3 bb3 eb4 g4"), ("ab2", "ab3 c4 f4 ab4")],
    [("bb2", "g3 bb3 eb4 g4"), ("bb2", "ab3 bb3 d4 f4")],
    [("eb2", "g3 bb3 eb4 g4"), ("eb2", "g3 bb3 eb4 g4")],
];

/// The melody (an eighth is 2 rows, a bar 24), from the introduction bar.
const MELODY: &str = "r:24 |
    r:10 g4:2 g4:10 c5:2 |
    bb4:10 bb4:2 c5:4 c5:2 ab4:4 c5:2 |
    eb5:12 bb4:4 bb4:2 g4:4 f4:2 |
    eb4:4 eb4:2 g4:4 ab4:2 bb4:6 ab4:4 f4:2 |
    eb4:18 r:6 |
    r:12 g4:6 g4:4 g4:2 |
    bb4:10 bb4:2 c5:4 c5:2 ab4:4 c5:2 |
    eb5:12 bb4:4 bb4:2 a4:4 g4:2 |
    d5:6 bb4:4 c5:2 d5:5 f5:1 eb5:4 d5:2 |
    g4:16 r:6 bb4:2 |
    bb4:6 c5:6 f4:6 bb4:4 bb4:2 |
    c5:4 bb4:2 eb5:4 g4:2 c5:6 bb4:4 bb4:2 |
    bb4:6 c5:6 f4:6 bb4:4 bb4:2 |
    c5:4 bb4:2 eb5:4 g4:2 bb4:10 r:2 |
    eb5:18 d5:4 c5:2 |
    d5:22 d5:2 |
    f5:16 c5:2 c5:4 c5:2 |
    eb5:12 eb5:8 r:2 eb5:2 |
    g5:12 f5:10 bb4:2 |
    eb5:18 d5:4 c5:2 |
    bb4:16 bb4:1 d5:1 c5:4 bb4:2 |
    bb4:20 r:2 eb5:2 |
    f5:22 bb4:2 |
    g5:18 f5:4 f5:2 |
    eb5:12 d5:4 d5:2 eb5:4 f5:2 |
    eb5:20";

/// One time through the piece from `at`.
fn pass(s: &mut Score, at: f32, second: bool) {
    let half = s.rows_per_bar as f32 / 2.0;
    for (i, bar) in HARMONY.iter().enumerate() {
        let b = at + i as f32;
        let last = i == PASS_BARS - 1;
        for (h, (low, upper)) in bar.iter().enumerate() {
            let row = h as f32 * half;
            let p = pitches(upper);
            // The bass rings through each dotted half; the last bar holds.
            let len = if last { 22.0 } else { half - 0.5 };
            if !(last && h == 1) {
                s.note(BASS, b, row, pitch(low).unwrap(), len, 1.0);
            }
            if second {
                if !(last && h == 1) {
                    let n = s.note(ARP, b, row, p[0], if last { 22.0 } else { half - 0.3 }, 1.0);
                    n.arp = p.iter().map(|x| x - p[0]).collect();
                }
            } else if last {
                // The end: the chord once, held, broken from below.
                if h == 0 {
                    for (k, &m) in p.iter().enumerate() {
                        s.note(BROKEN, b, k as f32 * 2.0, m, 22.0 - k as f32 * 2.0, 0.8);
                    }
                }
            } else {
                // Adam's triplets: low, third, second, top, third, second.
                for (k, &j) in [0usize, 2, 1, 3, 2, 1].iter().enumerate() {
                    let accent = if k == 0 { 1.0 } else { 0.8 };
                    s.note(BROKEN, b, row + k as f32 * 2.0, p[j], 1.8, accent);
                }
            }
        }
    }
    let lead = if second { PULSE_LEAD } else { LEAD };
    let line = s.line(lead, at, MELODY, 0.97);
    s.echo(&line, ECHO, 3.0, 0.8);
}

pub fn song() -> Song {
    let mut s = Score::new(BPM, BEATS);
    let bar = s.bar();
    let length = BARS as f32 * bar;
    // Closed for the night-time first verse, opening for the refrain, wide
    // for "Fall on your knees" the second time, and closed again where the
    // loop begins.
    let opening = sweep(
        bar,
        &[
            (0.0, 0.5),
            (10.0, 0.7),
            (15.0, 0.9),
            (19.0, 1.1),
            (26.0, 0.6),
            (27.0, 0.6),
            (37.0, 0.85),
            (42.0, 1.4),
            (46.0, 1.7),
            (51.0, 1.0),
            (54.0, 0.5),
        ],
    );
    let auto: Auto = Arc::new(move |t| opening(t.rem_euclid(length)));
    let lead_tri = Inst {
        wave: Wave::Tri,
        attack: 0.06,
        decay: 0.6,
        sustain: 0.8,
        release: 0.7,
        filter: Filter::Low,
        cutoff: 3000.0,
        vib_delay: 0.45,
        vib_depth: 0.2,
        vib_rate: 5.2,
        vol: 0.18,
        pan: 0.12,
        send: 0.6,
        ..Inst::default()
    };
    let insts = vec![
        // BASS
        Inst {
            wave: Wave::Tri,
            attack: 0.02,
            decay: 1.6,
            sustain: 0.55,
            release: 0.9,
            filter: Filter::Low,
            cutoff: 1000.0,
            vol: 0.28,
            send: 0.2,
            ..Inst::default()
        },
        // BROKEN: the triplet chords, soft and plucked.
        Inst {
            wave: Wave::Pulse,
            attack: 0.01,
            decay: 0.35,
            sustain: 0.25,
            release: 0.45,
            pw: 0.35,
            pwm_depth: 0.25,
            pwm_rate: 0.2,
            filter: Filter::Low,
            cutoff: 950.0,
            cutoff_env: 700.0,
            res: 0.45,
            auto: auto.clone(),
            vol: 0.075,
            pan: -0.25,
            send: 0.55,
            ..Inst::default()
        },
        // ARP: the same chords as one fast arpeggio, the second time.
        Inst {
            wave: Wave::Pulse,
            attack: 0.02,
            decay: 0.9,
            sustain: 0.5,
            release: 0.6,
            pw: 0.3,
            pwm_depth: 0.2,
            pwm_rate: 0.3,
            filter: Filter::Low,
            cutoff: 1000.0,
            cutoff_env: 500.0,
            res: 0.55,
            arp_rate: 24.0,
            auto,
            vol: 0.085,
            pan: -0.25,
            send: 0.6,
            ..Inst::default()
        },
        // LEAD, the first time: triangle.
        lead_tri.clone(),
        // PULSE_LEAD, the second time: a warm filtered pulse.
        Inst {
            wave: Wave::Pulse,
            decay: 0.7,
            sustain: 0.7,
            pw: 0.42,
            pwm_depth: 0.12,
            pwm_rate: 0.4,
            cutoff: 1500.0,
            cutoff_env: 1100.0,
            res: 0.3,
            vib_depth: 0.24,
            vol: 0.11,
            send: 0.65,
            ..lead_tri.clone()
        },
        // ECHO of the melody: softer, on the other side.
        Inst {
            vol: 0.05,
            pan: -0.55,
            send: 0.9,
            ..lead_tri
        },
    ];
    pass(&mut s, 0.0, false);
    pass(&mut s, PASS_BARS as f32, true);

    Song {
        number: 13,
        key: "ohelganatt",
        title: "O helga natt",
        about: "E flat major, 12/8 at 54: Adolphe Adam's Cantique de Noël (1847), arranged for three SID voices",
        insts,
        notes: s.notes,
        length,
        delay: s.row * 3.0,
        credit: Some(Credit {
            title: "O helga natt",
            artist: "Adolphe Adam",
            comment: "NIRUX chiptune arrangement of Cantique de Noel (1847, public domain)",
        }),
        looped: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pitches on `inst` that start at `row` of `bar` (0-based).
    fn at(song: &Song, inst: usize, bar: usize, row: f32) -> Vec<f32> {
        let s = Score::new(BPM, BEATS);
        let t = s.at(bar as f32, row);
        let mut p: Vec<f32> = song
            .notes
            .iter()
            .filter(|n| n.inst == inst && (n.t - t).abs() < s.row * 0.5)
            .flat_map(|n| {
                if n.arp.is_empty() {
                    vec![n.midi]
                } else {
                    n.arp.iter().map(|a| n.midi + a).collect()
                }
            })
            .collect();
        p.sort_by(f32::total_cmp);
        p
    }

    #[test]
    fn length_tags_and_bars() {
        let song = song();
        let s = Score::new(BPM, BEATS);
        assert_eq!(s.rows_per_bar, 24);
        // A dotted quarter is six rows at 54 a minute.
        assert!((6.0 * s.row - 60.0 / 54.0).abs() < 1e-4);
        assert!((song.length - BARS as f32 * s.bar()).abs() < 1e-3);
        assert!(
            song.length > 200.0 && song.length < 260.0,
            "{}",
            song.length
        );
        assert!(song.looped);
        assert!(song.notes.iter().all(|n| n.t >= 0.0 && n.t < song.length));
        for b in 0..BARS {
            assert!(!at(&song, BASS, b, 0.0).is_empty(), "bar {}", b + 1);
        }
        assert_eq!(
            song.tags(),
            (
                "O helga natt",
                "Adolphe Adam",
                "NIRUX chiptune arrangement of Cantique de Noel (1847, public domain)"
            )
        );
        assert_eq!(song.file_name(), "nirux-13-ohelganatt.ogg");
    }

    #[test]
    fn every_melody_bar_is_whole() {
        // Every bar of the melody adds up to 24 rows (the last is held).
        for (i, bar) in MELODY.split('|').enumerate() {
            let rows: f32 = bar
                .split_whitespace()
                .map(|t| t.split_once(':').unwrap().1.parse::<f32>().unwrap())
                .sum();
            let want = if i == PASS_BARS - 1 { 20.0 } else { 24.0 };
            assert!((rows - want).abs() < 1e-4, "bar {}: {rows}", i + 1);
        }
        assert_eq!(MELODY.split('|').count(), PASS_BARS);
    }

    #[test]
    fn the_melody_and_the_triplets() {
        let song = song();
        // "O ho-ly night": G, G, C, B flat, from the end of bar 2.
        assert_eq!(at(&song, LEAD, 1, 10.0), pitches("g4"));
        assert_eq!(at(&song, LEAD, 1, 22.0), pitches("c5"));
        assert_eq!(at(&song, LEAD, 2, 0.0), pitches("bb4"));
        // "the stars are bright-ly shi-ning" ends on the low E flat.
        assert_eq!(at(&song, LEAD, 5, 0.0), pitches("eb4"));
        // "Fall on your knees": E flat over C minor, the high G later.
        assert_eq!(at(&song, LEAD, 15, 0.0), pitches("eb5"));
        assert_eq!(at(&song, BASS, 15, 0.0), pitches("c2"));
        assert_eq!(at(&song, LEAD, 19, 0.0), pitches("g5"));
        // The second time on the pulse lead, the same notes.
        assert_eq!(at(&song, PULSE_LEAD, PASS_BARS + 19, 0.0), pitches("g5"));
        // The first time the chords are broken triplets, six to a dotted
        // half; the second time one arpeggio.
        let s = Score::new(BPM, BEATS);
        let first = song
            .notes
            .iter()
            .filter(|n| n.inst == BROKEN && n.t < s.at(1.0, 0.0))
            .count();
        assert_eq!(first, 12);
        assert_eq!(at(&song, ARP, PASS_BARS, 0.0), pitches("g3 bb3 eb4 g4"));
        let count = |inst| song.notes.iter().filter(|n| n.inst == inst).count();
        assert_eq!(count(LEAD), count(PULSE_LEAD));
        assert_eq!(count(ECHO), 2 * count(LEAD));
        // Only E flat major and its neighbours: no G flat, D flat or E.
        for n in song.notes.iter().filter(|n| n.inst == LEAD) {
            let pc = n.midi as i32 % 12;
            assert!(pc != 6 && pc != 1 && pc != 4, "{} at {}", n.midi, n.t);
        }
    }
}
