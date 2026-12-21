//! The colours of a contrast theme of Windows (`system.md` 3.4), for the views, which make no calls to
//! Windows themselves.

use std::mem;
use tasklumen_ui::{gpui_kit, theme::SystemColors};
use windows::Win32::{
    Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
        COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
    },
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{
            SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        },
    },
};

/// The colours of the contrast theme that is on, or `None` if none is. Each window asks when it
/// draws: a few calls that only return numbers.
pub(crate) fn colors() -> Option<SystemColors> {
    #[cfg(feature = "fault-switches")]
    if let Some(id) = crate::faults::contrast() {
        let samples = &tasklumen_ui::theme::Tokens::get().contrasts;
        let sample = samples.iter().find(|palette| palette.id == id);
        return sample.and_then(|palette| palette.contrast);
    }
    let mut contrast = HIGHCONTRASTW {
        cbSize: mem::size_of::<HIGHCONTRASTW>() as u32,
        ..HIGHCONTRASTW::default()
    };
    // SAFETY: Windows writes into the structure, which says how long it is.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )
    };
    if asked.is_err() || !contrast.dwFlags.contains(HCF_HIGHCONTRASTON) {
        return None;
    }
    Some(SystemColors {
        window: colour(COLOR_WINDOW),
        window_text: colour(COLOR_WINDOWTEXT),
        gray_text: colour(COLOR_GRAYTEXT),
        hot_light: colour(COLOR_HOTLIGHT),
        highlight: colour(COLOR_HIGHLIGHT),
        highlight_text: colour(COLOR_HIGHLIGHTTEXT),
        button_face: colour(COLOR_BTNFACE),
        button_text: colour(COLOR_BTNTEXT),
    })
}

fn colour(index: SYS_COLOR_INDEX) -> gpui_kit::Hsla {
    // SAFETY: the call only returns a number.
    let bgr = unsafe { GetSysColor(index) };
    gpui_kit::rgb(from_bgr(bgr)).into()
}

/// `0x00BBGGRR` of Windows as `0xRRGGBB`.
fn from_bgr(bgr: u32) -> u32 {
    let (red, green, blue) = (bgr & 0xFF, (bgr >> 8) & 0xFF, (bgr >> 16) & 0xFF);
    red << 16 | green << 8 | blue
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_writes_its_colours_the_other_way_round() {
        assert_eq!(super::from_bgr(0x00FF_8000), 0x0080FF);
        assert_eq!(super::from_bgr(0x0012_3456), 0x563412);
    }
}
