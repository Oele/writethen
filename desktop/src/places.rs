//! Where the documents' windows are on the screen: the end of the View menu, which lists and arranges them
//! (spec/screen.md, CW1), and the places that the windows of files come back to.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use writethen_core::arrangement::Arrangement;
use writethen_core::view::Rect;

use crate::files::{name, why};
use crate::kept::{PLACES, WINDOW};
use crate::system;
use crate::window::{App, Window};
use crate::words::say;

/// Where a window is, or goes back to when it is maximized no more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Place {
    /// Its corner, in the screen's dots; none where the system does not tell or leaves that to others.
    pub at: Option<(i32, i32)>,
    /// In the page's dots.
    pub size: (i32, i32),
    pub maximized: bool,
}

/// The part of a screen that windows have, in the dots of all screens together, and how many of these one
/// of the page's is.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub room: Rect,
    pub scale: f64,
}

/// The size of a new window before there was another.
pub const SIZE: (i32, i32) = (860, 1000);
/// The smallest that Clean Up Windows… makes one: as wide as on the Mac, and higher, for the menus are in it.
pub const SMALLEST: (f64, f64) = (420., 320.);
/// So many files' windows have a place.
const KEPT: usize = 100;
/// The title as far as the hand needs it, and how high it is at least.
const TITLE: (f64, f64) = (100., 28.);

impl Place {
    /// So large, where the system wants it, on a screen with this room.
    pub fn of_size(size: (i32, i32), maximized: bool, room: Option<(i32, i32)>) -> Self {
        let (across, down) = room.map_or(size, |(across, down)| (across, down - system::TITLE));
        let size = (size.0.clamp(400, across.max(400)), size.1.clamp(300, down.max(300)));
        Self { at: None, size, maximized }
    }

    /// The same on the screens there are now: no larger than its screen, and all on it if its title would be
    /// out of reach.
    fn within(mut self, screens: &[Screen]) -> Self {
        let Some((x, y)) = self.at else { return self };
        let (x, y) = (f64::from(x), f64::from(y));
        let title =
            |width: i32, scale: f64| Rect { x, y, width: f64::from(width) * scale, height: TITLE.1 * scale };
        let Some(screen) = nearest(screens, |scale| title(self.size.0, scale)) else { return self };
        let (room, scale) = (screen.room, screen.scale);
        let largest = [room.width, room.height].map(|length| (length / scale) as i32);
        self.size = (self.size.0.min(largest[0]), self.size.1.min(largest[1] - system::TITLE));
        let seen = shared(&room, &title(self.size.0, scale));
        if seen.width < TITLE.0 * scale || seen.height < TITLE.1 * scale * 0.7 {
            let inside = |at: f64, size: i32, from: f64, room: f64| {
                at.min(from + room - f64::from(size) * scale).max(from) as i32
            };
            let x = inside(x, self.size.0, room.x, room.width);
            self.at = Some((x, inside(y, self.size.1 + system::TITLE, room.y, room.height)));
        }
        self
    }
}

/// What two rectangles have in common; how far they are apart, below zero, if that is nothing.
fn shared(one: &Rect, other: &Rect) -> Rect {
    let (x, y) = (one.x.max(other.x), one.y.max(other.y));
    let width = (one.x + one.width).min(other.x + other.width) - x;
    Rect { x, y, width, height: (one.y + one.height).min(other.y + other.height) - y }
}

/// The screen with the most of something, or else the one it is nearest to; its size may depend on the scale.
fn nearest(screens: &[Screen], what: impl Fn(f64) -> Rect) -> Option<Screen> {
    let most = |screen: &Screen| {
        let Rect { width, height, .. } = shared(&screen.room, &what(screen.scale));
        if width > 0. && height > 0. { width * height } else { width.min(0.) + height.min(0.) }
    };
    screens.iter().copied().max_by(|one, other| most(one).total_cmp(&most(other)))
}

impl App {
    /// Where the window of a file was, or none for one that has no place yet.
    pub fn place_of(&self, file: &Path) -> Option<Place> {
        let file = key(file);
        let (_, place) = self.places().into_iter().rfind(|(path, _)| *path == file)?;
        Some(match place.at {
            Some(_) => place.within(&self.system.screens()),
            None => Place::of_size(place.size, place.maximized, self.system.room()),
        })
    }

    /// The files that had a window last, the newest at the end.
    fn places(&self) -> Vec<(String, Place)> {
        self.kept.get(PLACES).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// The place of a new window: as large as the last one was left.
    pub fn usual_place(&self) -> Place {
        let kept: Option<(i32, i32, bool)> =
            self.kept.get(WINDOW).and_then(|text| serde_json::from_str(&text).ok());
        let (width, height, maximized) = kept.unwrap_or((SIZE.0, SIZE.1, false));
        Place::of_size((width, height), maximized, self.system.room())
    }

    pub fn keep_size(&self, place: Place) {
        let ((width, height), maximized) = (place.size, place.maximized);
        self.keep(WINDOW, &json!((width, height, maximized)));
    }

    fn keep(&self, name: &str, what: &Value) {
        if let Err(error) = self.kept.set(name, Some(&what.to_string())) {
            eprintln!("writethen: the window's place is not kept: {}", why(&error));
        }
    }

    /// The windows with documents, in the order they were made.
    fn documents(&self) -> Vec<Rc<Window>> {
        self.windows().into_iter().filter(|window| !window.guide).collect()
    }

    /// The names of the documents, with their folders where two are called the same.
    fn names(&self) -> Vec<String> {
        let windows = self.documents();
        let names: Vec<_> = windows.iter().map(|window| window.name()).collect();
        let named = |(window, own): (&Rc<Window>, &String)| {
            let folder = window.file().and_then(|file| system::real(&file).parent().map(name));
            match folder.filter(|_| names.iter().filter(|name| *name == own).count() > 1) {
                Some(folder) => format!("{own} – {folder}"),
                None => own.clone(),
            }
        };
        windows.iter().zip(&names).map(named).collect()
    }

    /// What a new document is called in English: Untitled, or with the first number that no other has.
    pub fn untitled(&self) -> String {
        let names: Vec<_> = self.documents().iter().map(|window| window.name()).collect();
        let numbered = |n| if n == 1 { "Untitled".into() } else { format!("Untitled {n}") };
        (1..)
            .map(numbered)
            .find(|name: &String| !names.contains(&say(name)))
            .expect("there are more numbers than windows")
    }
}

fn key(file: &Path) -> String {
    system::real(file).to_string_lossy().into()
}

impl Window {
    /// What its document is called: the title without its end and the dot of one with changes.
    pub fn name(&self) -> String {
        let title = self.title();
        let name = title.strip_suffix(" – WriteThen").unwrap_or(&title);
        name.strip_prefix("• ").unwrap_or(name).into()
    }

    /// For the end of the View menu of this window, which is the one in front.
    pub fn listed(&self) -> Value {
        let windows = self.app.documents().into_iter().zip(self.app.names()).map(
            |(window, name)| json!({ "window": window.number, "name": name, "front": std::ptr::eq(&*window, self) }),
        );
        let can = self.app.system.places_windows();
        json!({
            "windows": windows.collect::<Value>(),
            "cleanUp": can,
            "sendBehind": can && self.and_behind().len() > 1,
        })
    }

    /// This window and the others from front to back, without those that are minimized.
    fn and_behind(&self) -> Vec<Rc<Window>> {
        let mut windows = self.app.system.stacked(self.app.documents());
        // It is in front, though the system may know that a moment later.
        windows.sort_by_key(|window| !std::ptr::eq(&**window, self));
        windows
    }

    /// Puts it behind all others, and the next one in front.
    pub fn send_behind(&self) {
        let windows = self.and_behind();
        if let [_, next, ..] = &windows[..]
            && let Some(last) = windows.last()
        {
            self.go_behind(last);
            next.present();
        }
    }

    /// Clean Up Windows…, on the screen where this one is.
    pub async fn arrange(&self, arrangement: Arrangement) {
        let windows = self.and_behind();
        let front = self.outline();
        let Some(Screen { room, scale }) = nearest(&self.app.system.screens(), |_| front) else { return };
        let mut widths = Vec::new();
        for window in &windows {
            let paper = system::within(QUICK, window.run("writethen.view.pages[0].width")).await;
            let paper = paper.and_then(|paper| paper.ok()?.as_f64()).unwrap_or(612.);
            // With the scroll bar and some grey.
            widths.push((paper + 48.) * scale);
        }
        let smallest = (SMALLEST.0 * scale, SMALLEST.1 * scale);
        let frames = arrangement.frames(&widths, (room.width, room.height), smallest, self.title_height());
        let mut before: Option<&Rc<Window>> = None;
        let mut placed = Vec::new();
        for (window, frame) in windows.iter().zip(frames) {
            window.restore().await;
            if window.is_gone() {
                continue;
            }
            let place = Rect { x: room.x + frame.x, y: room.y + frame.y, ..frame };
            window.put(place);
            placed.push((window, place));
            // Windows puts one that was maximized before the others.
            if let Some(before) = before.filter(|before| !before.is_gone()) {
                window.go_behind(before);
            }
            before = Some(window);
        }
        // Under X11 the desktop may still have been at work on one that was maximized, and what its title and border take
        // was not known yet.
        for _ in 0..20 {
            system::pause(Duration::from_millis(50)).await;
            placed.retain(|(window, place)| !window.is_gone() && !is_near(window.outline(), *place));
            if placed.is_empty() {
                break;
            }
            placed.iter().for_each(|(window, place)| window.put(*place));
        }
    }

    /// It has moved or has another size: once that rests it is kept. So its place is also known when nobody
    /// closes it, as at a logout.
    pub fn moved(self: &Rc<Self>) {
        if !self.moving.replace(true) {
            let window = self.clone();
            system::spawn(async move {
                system::pause(QUICK).await;
                window.moving.set(false);
                if !window.is_gone() {
                    window.rests();
                    window.keep_place();
                }
            });
        }
    }

    /// Keeps where it is for the next time that its file is opened.
    pub fn keep_place(&self) {
        let Some(file) = self.file() else { return };
        let (own, mut places) = ((key(&file), self.place()), self.app.places());
        if places.last() != Some(&own) {
            places.retain(|(path, _)| *path != own.0);
            places.push(own);
            let old = places.len().saturating_sub(KEPT);
            self.app.keep(PLACES, &json!(places[old..]));
        }
    }
}

const QUICK: Duration = Duration::from_secs(1);

/// Whether two places are the same, but for what a screen rounds.
fn is_near(a: Rect, b: Rect) -> bool {
    [a.x - b.x, a.y - b.y, a.width - b.width, a.height - b.height].iter().all(|by| by.abs() < 2.)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: f64, y: f64, width: f64, height: f64, scale: f64) -> Screen {
        Screen { room: Rect { x, y, width, height }, scale }
    }

    #[test]
    fn a_window_stays_in_reach() {
        let place = |x, y| Place { at: Some((x, y)), size: (800, 700), maximized: false };
        let one = [screen(0., 30., 1280., 994., 1.)];
        // Partly beside the screen or below it, as somebody has put it there.
        for (x, y) in [(100, 100), (-600, 200), (1100, 990), (0, 30)] {
            assert_eq!(place(x, y).within(&one), place(x, y));
        }
        // Too far, also only just.
        assert_eq!(place(2000, 100).within(&one), place(480, 100));
        assert_eq!(place(1200, 1010).within(&one), place(480, 324 - system::TITLE));
        assert_eq!(place(-750, -400).within(&one), place(0, 30));
        // On a second screen, and when that has gone or has become smaller.
        let two = [one[0], screen(1280., 0., 1920., 1080., 1.)];
        assert_eq!(place(2000, 100).within(&two), place(2000, 100));
        let small = [one[0], screen(1280., 0., 640., 480., 1.)];
        assert_eq!(
            place(1300, 10).within(&small),
            Place { size: (640, 480 - system::TITLE), ..place(1300, 10) }
        );
        // Dots of the page that are two of the screen's.
        let fine = [screen(0., 0., 2560., 2000., 2.)];
        assert_eq!(place(2300, 1900).within(&fine), place(2300, 1900));
        assert_eq!(place(2400, 100).within(&fine), place(960, 100));
        // Where the system has the places, or tells of no screen.
        let anywhere = Place { at: None, ..place(0, 0) };
        assert_eq!(anywhere.within(&one), anywhere);
        assert_eq!(place(9000, 0).within(&[]), place(9000, 0));
    }

    #[test]
    fn a_new_window_fits_the_screen() {
        let size = |size, room| Place::of_size(size, false, room).size;
        assert_eq!(size(SIZE, Some((1920, 1050))), SIZE);
        assert_eq!(size(SIZE, Some((1024, 728))), (860, 728 - system::TITLE));
        assert_eq!(size((10, 10), None), (400, 300));
    }
}
