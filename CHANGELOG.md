# Changelog

## 0.5.0 (2026-12-15)

### Changed

- The demo keeps its even 50 frames a second on a slow CPU: each frame is
  drawn one frame ahead for its own deadline and reaches the X server
  through shared memory (MIT-SHM, NIRUKIT 0.14.0 `paint::Upload`); at the
  deadline only the scaled copy to the screen is left. Deadlines stay
  absolute. Measured in a private Xvfb with the CPU held to 25 % of a core:
  late frames 27 to 0, frame interval sd 2.05 to 0.61 ms; at 5 %: late
  frames 121 to 52; wakeups about 155 to 105 a second. A remote display, a
  server without MIT-SHM or `NIRU_NO_SHM=1` gets exactly the old path. Same
  pixels.
- `NIRUDEMO_FRAMES=N` (tests only) draws frame k at k/50 s and holds frame N.

## 0.4.1 (2026-12-14)

- A demo you start yourself (`nirudemo`, Super+Alt+D, the launcher) plays
  its music even while Do Not Disturb is on: DND is for notifications, not
  for something you asked for. The screensaver scene (`--into`) still stays
  silent while DND is on, and `--silent` still turns the music off.

## 0.4.0 (2026-12-14)

- Demo 1 is now "NIRUX - DEMO I - THE EPIC WM" (key `epic-wm`), the
  default demo (`nirudemo`, Super+Alt+D, `demo` in the launcher). Binary
  rain in the theme colours falls into the chrome NIRUX logo of NIRULOCK and
  NIRUSCREENSAVER (from `nirukit::chrome`, one source for the logo), then
  copper bars and a sheen across the logo, a starfield and a sine scroller
  ("NIRUX, A MINIMAL X11 DESKTOP" and the greetings) with the logo bouncing
  on the beat, a build with a snare roll and a flash on the key change, and
  a finale with the title card and a fade to black where the music loops.
  All of it follows the sections and drums of its music.
- Song 14, "Bifröst": the NIRUX signature tune, an original piece in the
  style of the C64 game music of the mid 1980s for strictly three SID
  voices (lead with delayed vibrato and slides, bouncing pulse bass with
  octave jumps, fast arpeggios through a filter sweep, drums made by wave
  switching on the bass and arpeggio voices). E minor at 140 BPM with a key
  change up to F sharp minor, about three minutes, looped without a seam.
  It is `nirux-14-bifrost.ogg` in the music archive, tagged title
  `Bifröst`, artist `NIRUX`, track 14.
- The Ginnungagap demo is retired (its song, `nirux-1-ginnungagap.ogg`,
  stays and still plays in the lock and the screensaver). `nirudemo
  ginnungagap` plays demo 1 with a short note instead of failing.
- The synthesizer can cut a note where the next one on its voice begins
  (`Note::cut`) and switch waves during a note (`Inst::table`). Songs 1 to
  13 render to exactly the same samples as before.
- The frame has full-colour pixels over its levels (`Frame::paint`), and
  demos get the theme palette in their context.
- `NIRUDEMO_TRACE=FILE` writes the frame times, for measuring frame pacing.
- Rust 1.85 or later (NIRUKIT's baseline).

## 0.3.0 (2026-12-05)

- Song 13, "O helga natt": Cantique de Noël by Adolphe Adam (1847, public
  domain), the Christmas song Jussi Björling made his own, arranged for NIRUX
  in the SID sound. E flat major in 12/8: a triangle bass, Adam's broken
  triplet chords on a filtered pulse the first time and one shimmering
  arpeggio the second time, a lead with delayed vibrato and a quiet echo,
  and a low-pass filter that opens for "Fall on your knees". It is
  `nirux-13-ohelganatt.ogg` in the music archive, tagged title
  `O helga natt`, artist `Adolphe Adam`, track 13, about four minutes, and it
  loops without a seam. It has no demo of its own: it was made for the
  NIRULOCK `jussi` layout, where it is the pause music.

## 0.2.0

- Song 12, "Gymnopédie": Gymnopédie No. 1 by Erik Satie (1888, public
  domain), arranged for NIRUX in the SID sound (bass, chords with pulse-width
  movement or a soft arpeggio, a lead with delayed vibrato, a resonant filter
  sweep and a quiet echo). It is `nirux-12-gymnopedie.ogg` in the music
  archive, tagged title `Gymnopedie No. 1`, artist `Erik Satie`, track 12,
  and it loops without a seam. It has no demo of its own.
- Songs can carry a credit (title, artist and comment tags) and can be
  rendered as seamless loops; `tools/render-music.sh` gives a looped song one
  measured gain instead of the dynamic loudness filter. Songs 1 to 11 render
  exactly as before.

## 0.1.0

- First release: demo 1, "Ginnungagap", on every screen in the theme colours,
  with its music; any key or click ends it, and a NIRULOCK on the same display
  ends it at once.
- `--into WINDOW [--loop] [--silent]` for the NIRUSCREENSAVER `demo` scene.
- `--list` and `--songs` for the launcher and NIRUX.
- The NIRUX music: eleven original chiptunes (`nirux-1-ginnungagap` to
  `nirux-11-gimle`), rendered from source by a small SID-like synthesizer and
  shipped as `nirudemo-music.tar`.
