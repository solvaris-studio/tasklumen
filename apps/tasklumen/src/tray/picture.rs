//! Which picture the icon in the tray shows (`contracts.md` C51): the load of the processor in five
//! steps, a dash without a reading, or the lit tile while Tasklumen says what slows the PC down.
//!
//! The pictures are drawn for each size in pixels and are never scaled (`assets/logo/tray`).

use tasklumen_core::{
    model::Snapshot,
    rules::{Verdict, VerdictState},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picture {
    /// 0 up to 20%, 4 above 80%.
    Level(u8),
    NoReading,
    Attention,
}

/// The taskbar behind the icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ground {
    Dark,
    Light,
    /// Windows shows its accent colour on the taskbar.
    Accent,
    /// A contrast theme with light text.
    White,
    /// A contrast theme with dark text.
    Black,
}

/// Remembers the last step, so that a load at the edge of two steps does not make the icon flicker.
#[derive(Debug, Default)]
pub(super) struct Chooser {
    step: Option<u8>,
}

impl Chooser {
    pub(super) fn next(&mut self, snapshot: Option<&Snapshot>) -> Picture {
        let verdict = snapshot.and_then(|snapshot| snapshot.verdict.as_deref());
        let load = snapshot
            .and_then(|snapshot| snapshot.cpu.get())
            .and_then(|cpu| cpu.total.value())
            .map(|total| total.get());
        self.choose(verdict.is_some_and(is_certain), load)
    }

    fn choose(&mut self, finding: bool, load: Option<f32>) -> Picture {
        self.step = load.map(|load| step(self.step, load));
        match self.step {
            _ if finding => Picture::Attention,
            Some(step) => Picture::Level(step),
            None => Picture::NoReading,
        }
    }
}

/// Only what Tasklumen is sure of, and only while it is true, as everywhere else.
fn is_certain(verdict: &Verdict) -> bool {
    matches!(verdict.state, VerdictState::Finding) && !verdict.early && !verdict.ended
}

/// The step changes only when the load is 3 points past the edge.
fn step(last: Option<u8>, load: f32) -> u8 {
    let past = |by: f32| [0.2, 0.4, 0.6, 0.8].map(|edge| u8::from(load > edge + by));
    let count = |by: f32| past(by).iter().sum();
    match last {
        Some(last) => last.clamp(count(0.03), count(-0.03)),
        None => count(0.),
    }
}

macro_rules! pictures {
    ($ground:literal) => {
        [
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-level-1.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-level-2.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-level-3.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-level-4.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-level-5.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-no-reading.ico"
            )),
            include_bytes!(concat!(
                "../../../../assets/logo/tray/",
                $ground,
                "-attention.ico"
            )),
        ]
    };
}

/// The drawing for a place of `size` pixels: its own one, or the largest that fits. A PNG file, with
/// its size.
pub(super) fn drawing(picture: Picture, ground: Ground, size: u32) -> Option<(&'static [u8], u32)> {
    let of_ground: [&'static [u8]; 7] = match ground {
        Ground::Dark => pictures!("dark"),
        Ground::Light => pictures!("light"),
        Ground::Accent => pictures!("accent"),
        Ground::White => pictures!("white"),
        Ground::Black => pictures!("black"),
    };
    let index = match picture {
        Picture::Level(step) => usize::from(step.min(4)),
        Picture::NoReading => 5,
        Picture::Attention => 6,
    };
    let file = *of_ground.get(index)?;
    let count = u16::from_le_bytes(*file.get(4..6)?.first_chunk()?);
    let entries = file.get(6..)?.as_chunks::<16>().0;
    let sizes = entries.iter().take(usize::from(count));
    // Windows never asks for less than the smallest one.
    let entry = sizes
        .clone()
        .filter(|entry| u32::from(entry[0]) <= size)
        .max_by_key(|entry| entry[0])
        .or_else(|| sizes.min_by_key(|entry| entry[0]))?;
    let number = |at: usize| {
        let bytes = entry.get(at..)?.first_chunk()?;
        usize::try_from(u32::from_le_bytes(*bytes)).ok()
    };
    let (length, start) = (number(8)?, number(12)?);
    Some((
        file.get(start..start.checked_add(length)?)?,
        u32::from(entry[0]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_does_not_flicker_at_an_edge() {
        let mut chooser = Chooser::default();
        let mut shown = |load: f32| match chooser.choose(false, Some(load)) {
            Picture::Level(step) => step,
            other => panic!("{other:?}"),
        };
        // The first one is simply the step of the load.
        assert_eq!(shown(0.21), 1);
        assert_eq!([0.19, 0.22, 0.18].map(&mut shown), [1, 1, 1]);
        assert_eq!([0.16, 0.21, 0.22].map(&mut shown), [0, 0, 0]);
        // Over several steps at once, but not over the last edge by less than 3 points.
        assert_eq!([0.82, 0.84, 1.0].map(&mut shown), [3, 4, 4]);
        assert_eq!([0.79, 0.38, 0.0].map(&mut shown), [4, 2, 0]);
    }

    #[test]
    fn only_a_finding_lights_the_icon() {
        let mut chooser = Chooser::default();
        assert_eq!(chooser.next(None), Picture::NoReading);
        assert_eq!(chooser.choose(false, Some(0.5)), Picture::Level(2));
        assert_eq!(chooser.choose(true, Some(0.5)), Picture::Attention);
        assert_eq!(chooser.choose(true, None), Picture::Attention);
        assert_eq!(chooser.choose(false, None), Picture::NoReading);
        assert_eq!(chooser.choose(false, Some(0.61)), Picture::Level(3));
    }

    #[test]
    fn every_picture_has_every_size() {
        let levels = (0..5).map(Picture::Level);
        for picture in levels.chain([Picture::NoReading, Picture::Attention]) {
            for ground in [
                Ground::Dark,
                Ground::Light,
                Ground::Accent,
                Ground::White,
                Ground::Black,
            ] {
                let mut found = Vec::new();
                for size in [8, 16, 17, 20, 24, 28, 32, 36, 39, 40, 48, 56, 64, 200] {
                    let (png, real) = drawing(picture, ground, size).unwrap();
                    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
                    let width = u32::from_be_bytes(*png[16..].first_chunk().unwrap());
                    assert_eq!(width, real);
                    found.push(real);
                }
                let expected = [16, 16, 16, 20, 24, 28, 32, 36, 36, 40, 48, 56, 64, 64];
                assert_eq!(found, expected, "{picture:?} {ground:?}");
            }
        }
    }
}
