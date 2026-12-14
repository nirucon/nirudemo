//! The demos. Each is one module here and one [`Info`] entry in [`all`]:
//! its number, key, title, soundtrack (a song from [`crate::songs`]),
//! length and a line about it. Everything else (the command line, the
//! launcher's Demos view, the screensaver scene) reads the list, so a new
//! demo needs nothing more. The first entry is the default demo.

use crate::gfx::Frame;
use crate::theme::Palette;

mod epic_wm;

/// What a demo knows about the machine it runs on.
#[derive(Clone, Debug, Default)]
pub struct Context {
    /// The host name, for the greetings.
    pub host: String,
    /// The theme colours: the levels of the frame are made from them, and
    /// full-colour parts (the chrome NIRUX logo) use them directly.
    pub palette: Palette,
}

pub trait Demo {
    /// Draw the frame at `t` seconds from the start.
    fn draw(&mut self, frame: &mut Frame, t: f32);
}

pub struct Info {
    pub number: u32,
    pub key: &'static str,
    pub title: &'static str,
    /// The number of its song in [`crate::songs`].
    pub song: u32,
    pub seconds: f32,
    pub about: &'static str,
    pub make: fn(&Context) -> Box<dyn Demo>,
}

pub fn all() -> Vec<Info> {
    vec![epic_wm::info()]
}

/// Keys of demos NIRUDEMO no longer has. Asking for one plays the default
/// demo (see [`retired`]), so a launcher entry, a key binding or a setting
/// that still names it keeps working.
pub const RETIRED: &[&str] = &["ginnungagap"];

/// Whether `which` names a retired demo.
pub fn retired(which: &str) -> bool {
    RETIRED.contains(&which.trim().to_ascii_lowercase().as_str())
}

/// A demo by number or key; `None` and a retired key mean the default (the
/// first).
pub fn find(which: Option<&str>) -> Option<Info> {
    let list = all();
    match which {
        None => list.into_iter().next(),
        Some(w) if retired(w) => list.into_iter().next(),
        Some(w) => {
            let w = w.trim().to_ascii_lowercase();
            list.into_iter()
                .find(|d| d.number.to_string() == w || d.key == w)
        }
    }
}

/// `--list`: NUMBER, KEY, TITLE, SECONDS and the description, tab separated.
pub fn list_lines() -> Vec<String> {
    all()
        .iter()
        .map(|d| {
            format!(
                "{}\t{}\t{}\t{:.0}\t{}",
                d.number, d.key, d.title, d.seconds, d.about
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demo_has_a_song_and_draws() {
        let songs = crate::songs::all();
        for (i, d) in all().iter().enumerate() {
            assert_eq!(d.number as usize, i + 1, "demos are numbered in order");
            assert!(
                d.key
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                "{}",
                d.key
            );
            assert!(!d.title.contains('\t') && !d.about.contains('\t'));
            assert!(!RETIRED.contains(&d.key));
            let song = songs
                .iter()
                .find(|s| s.number == d.song)
                .expect("its song exists");
            assert!(
                d.seconds <= song.length + 0.5,
                "{} is longer than its music",
                d.key
            );
            let mut demo = (d.make)(&Context {
                host: "othala".into(),
                palette: Palette::default(),
            });
            let mut f = Frame::new();
            let mut lit = 0;
            for k in 0..200 {
                demo.draw(&mut f, k as f32 * d.seconds / 200.0);
                lit += f.px.iter().filter(|&&p| p > 0).count();
            }
            assert!(lit > 0, "{} draws something", d.key);
        }
    }

    #[test]
    fn the_epic_wm_is_the_default_and_old_keys_find_it() {
        let first = find(None).unwrap();
        assert_eq!(first.number, 1);
        assert_eq!(first.key, "epic-wm");
        assert_eq!(first.title, "NIRUX - DEMO I - THE EPIC WM");
        assert_eq!(first.song, 14);
        assert_eq!(find(Some("EPIC-WM")).unwrap().number, 1);
        assert_eq!(find(Some("1")).unwrap().key, "epic-wm");
        // Ginnungagap was demo 1 up to NIRUDEMO 0.3; its song stays.
        assert!(retired("Ginnungagap"));
        assert_eq!(find(Some("ginnungagap")).unwrap().key, "epic-wm");
        assert!(find(Some("99")).is_none());
        assert!(list_lines()[0].starts_with("1\tepic-wm\tNIRUX - DEMO I - THE EPIC WM\t178\t"));
    }
}
