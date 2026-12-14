# NIRUDEMO

Demoscene demos for NIRUX, in your theme colours, and the NIRUX music.

**Status: beta** · Part of the [NIRUX](https://github.com/nirucon/nirux) suite · [MIT License](LICENSE)

## About

NIRUDEMO is the NIRUX easter egg: a realtime demo in the spirit of the home
computer intros of the 1980s and 1990s. "NIRUX - DEMO I - THE EPIC WM" opens
with binary rain that falls into the chrome NIRUX logo of the lock screen,
then has copper bars, a sheen across the logo, a starfield, a sine scroller
and the logo bouncing on the beat of its own tune. It draws at 320 by 180
pixels and scales that up with sharp pixels on every screen, and all its
colours come from the active NIRUX theme.

It also makes the NIRUX music: twelve original chiptunes in minor keys,
between dark ambient, the C64 sound (fast arpeggios, pulse bass, vibrato and
echo) and calm pieces in the spirit of Erik Satie, among them "Bifröst", the
NIRUX signature tune for three SID voices, and two arrangements:
Gymnopédie No. 1 by Erik Satie (1888, public domain) and "O helga natt",
Cantique de Noël by Adolphe Adam (1847, public domain).
They are written as notes in Rust and rendered by a small SID-like
synthesizer, so every release builds the same music from source. NIRUX
installs them in `~/.local/share/nirux/music/` as `nirux-1-ginnungagap.ogg`
to `nirux-14-bifrost.ogg`, and they are the default pause music of
NIRULOCK and the NIRUSCREENSAVER music scenes.

## Use

| Command | Does |
| --- | --- |
| `nirudemo` | Plays demo 1, "NIRUX - DEMO I - THE EPIC WM", on every screen with its music. Any key or click ends it. |
| `nirudemo N` or `nirudemo KEY` | Plays demo N (or by key, such as `epic-wm`). A retired key such as `ginnungagap` plays demo 1 with a short note. |
| `nirudemo --list` | Lists the demos: number, key, title, seconds and a description, tab separated. |
| `nirudemo --songs` | Lists the music: number, key, title, seconds, file name and a description. |
| `nirudemo --into WINDOW [--loop] [--silent]` | Draws into an existing window and takes no input (the NIRUSCREENSAVER `demo` scene). |

In NIRUX the demo is also on `Super+Alt+D`, on `demo` in the launcher
(`Super+P`), and in the launcher's Demos view (`nirulauncher --demos`).

The music plays with `pw-play`, `ffplay` or `mpv`, whichever is installed
first. It stays off with `--silent`. A demo you start yourself (`nirudemo`,
`Super+Alt+D`, the launcher) plays its music even while Do Not Disturb is
on, since DND is for notifications; the screensaver scene (`--into`) stays
silent while DND is on. When a
NIRULOCK starts on the same display, the demo ends at once, so it never holds
the keyboard the lock needs.

## The demos

| # | Key | Title | Music | Parts |
| --- | --- | --- | --- | --- |
| 1 | `epic-wm` | NIRUX - DEMO I - THE EPIC WM | nirux-14-bifrost | Binary rain that becomes the chrome NIRUX logo, copper bars and a sheen, a starfield and a sine scroller with the logo bouncing on the beat, a build to the key change, the logo in full glory and the title card |

Demo 1 follows its music section by section (the bars of Bifröst): the
intro rain gathers into the logo over the first eight bars, the copper bars
pulse on the bass drum, the logo lands on every beat while the drums play
and floats through the calm bridge, the stars speed up and the logo shakes
on the snare roll of the build, a flash marks the key change, and the
picture fades to black on the last bar, where the music loops. The logo is
the one NIRULOCK and NIRUSCREENSAVER show (`nirukit::chrome`, the same
pixels and colours): silver above, the theme's accent below (the NIRUX
amber when the accent is grey).

Ginnungagap, the first NIRUDEMO demo (0.1 to 0.3), is retired; its song
stays. `nirudemo ginnungagap` plays demo 1.

## The music

| # | Title | Character |
| --- | --- | --- |
| 1 | Ginnungagap | D minor, 76 BPM: the void, a waking arpeggio, a bouncing bass and a lead with its echo |
| 2 | Yggdrasil | A minor, 84 BPM: the world tree rising, a bouncing bass and two lead themes |
| 3 | Hel | E minor, 3/4: a calm, Satie-like sway between two chords |
| 4 | Fimbulvetr | C minor, 56 BPM: wind, deep pads, a slow heartbeat and far bells |
| 5 | Mimir | F sharp minor, 60 BPM: slow and free like a gnossienne |
| 6 | Surtr | E minor, 104 BPM: the most driving piece, with a growling breakdown |
| 7 | Norns | G minor, 72 BPM: three figures of different lengths drift against each other |
| 8 | Nidhogg | B Phrygian, 68 BPM: a heavy growl and circling bells |
| 9 | Vanaheim | F minor, 3/4: a pastoral, Satie-like waltz |
| 10 | Ragnarok | C sharp minor, 96 BPM: a heartbeat, a climax and a collapse into wind |
| 11 | Gimle | A minor, 64 BPM: a calm, hopeful close that ends on a major chord |
| 12 | Gymnopédie | D major, 3/4 at 70 BPM: Erik Satie's Gymnopédie No. 1 for three SID voices, looped |
| 13 | O helga natt | E flat major, 12/8 at 54: Adolphe Adam's Cantique de Noël for three SID voices, looped |
| 14 | Bifröst | E minor, 140 BPM: the NIRUX signature tune and the music of demo 1, strictly three SID voices, looped |

"Bifröst" is an original NIRUX piece in the style of the C64 game music of
the mid 1980s (it quotes no existing tune). It keeps to three voices like
the SID: a pulse lead with delayed vibrato and slides, a bouncing pulse bass
with octave jumps, and fast chord arpeggios through a sweeping resonant
filter. The drums share the voices the way C64 musicians did it: the bass
drum is a noise click that switches to a falling pulse on the bass voice,
and the snare (noise, a falling pulse, noise) breaks into the arpeggio on
beats two and four. Every note is cut where the next one on its voice
begins, so never more than three sound at once. It runs intro, main theme,
second theme, a calmer bridge without drums, a build that changes key, both
themes a whole tone higher (F sharp minor) and a coda that turns back to E
minor, about three minutes, and it loops without a seam. Tags: title
`Bifröst`, artist `NIRUX`, track 14.

Gymnopédie No. 1 by Erik Satie (1888, public domain), arranged for NIRUX.
The arrangement is written from the score: a soft triangle bass on the first
beat, the G major 7 and D major 7 chords on the second and third (pulse with
slow pulse-width movement the first time, a gentle arpeggio the second time)
under a resonant low-pass sweep, and the melody with a delayed vibrato and a
quiet echo. It plays the piece twice, with both of Satie's endings, and is
made to loop: the file ends exactly where it begins, with the echo of its
end sounding over its start, so a player that loops it has no gap or click.
Its tags are title `Gymnopedie No. 1`, artist `Erik Satie`, album
`NIRUX music`, track 12, and a comment that it is a NIRUX chiptune
arrangement; the other songs carry artist `NIRUX`. It has no demo of its own
(it was made for the Erik Satie lock layout of NIRULOCK).

"O helga natt" is Cantique de Noël by Adolphe Adam (1847, public domain),
known in Swedish as O helga natt and sung on Swedish radio by Jussi
Björling. The arrangement is written from the score, in E flat major and
12/8: a triangle bass on every dotted half, Adam's broken triplet chords on
a soft filtered pulse the first time and one shimmering arpeggio the second
time, and the melody on a triangle (then a warm pulse) with a delayed
vibrato and a quiet echo. The low-pass filter opens for "Fall on your
knees" and closes again, and the file loops without a seam like
Gymnopédie. Its tags are title `O helga natt`, artist `Adolphe Adam`, album
`NIRUX music`, track 13 and a comment that it is a NIRUX chiptune
arrangement. It has no demo of its own: it is the pause music of the
NIRULOCK `jussi` layout, a 1950s radio broadcast.

## Adding a demo

- A song is a module in `src/songs/` written with the `Score` notation (notes
  such as `d5:4 ~f5!:8`, chords, arpeggios, bass and drum patterns) and one
  line in `songs::all()`. An arrangement of someone else's piece sets
  `credit` (its title, artist and comment tags), and `looped: true` renders a
  song as a seamless loop of exactly `length` seconds. A song that keeps to
  three voices like the SID sets `Note::cut` (each note stops where the next
  one on its voice starts), and an instrument's `table` switches its wave
  during a note (the C64 drums).
- A demo is one module in `src/demos/` and one entry in `demos::all()`. The
  module implements `Demo::draw(frame, t)` (draw the whole frame for `t`
  seconds from the start) and returns an `Info`: its number (its place in
  the list, from 1), key (lower case, digits and `-`), title, the number of
  its song, its length in seconds (at most the song's) and one line about
  it. The first entry is the default demo. The command line, `--list`, the
  launcher's Demos view, `nirux demo` and the screensaver scene read the
  list, so they need no change.
- A demo gets the theme in `Context::palette` and the host name for its
  greetings. The frame has 256 levels on a ramp of the theme colours
  (`Frame::lift`, `set`, `text`, `triangle`) and full-colour pixels over
  them (`Frame::paint`), such as the chrome logo from `nirukit::chrome`.
- Sync to the music with the song's own constants (bars, rows, sections),
  as `epic_wm.rs` does with `songs::s14_bifrost`.
- A demo that is removed goes into `demos::RETIRED`, so a setting or key
  that still names it plays the default demo.
- `NIRUDEMO_TRACE=FILE nirudemo` writes one line per frame (when it reached
  the X server, the whole frame time and the drawing alone, in
  microseconds) for checking the frame pacing.

## Adding a song

- `cargo build --release && tools/render-music.sh` renders the music to
  `target/music/`; `nirudemo --still SECONDS FILE.ppm` draws one frame
  without a display.

## Build

```sh
cargo build --release
sh tests/smoke.sh target/release/nirudemo
```

Rust 1.85 or later (as NIRUKIT). The release builds a static binary and the music archive
`nirudemo-music.tar`; NIRUX installs both.
