//! The roles of a theme that are made from others (`system.md` 3.2 and 3.3). The accent colour can be
//! any colour: only its lightness moves, until everything on it and beside it can be read.
//!
//! Every step rounds to a colour of 8 bits a channel, as the design does. A test compares every role of
//! every theme with the values of the design.

use super::roles::{Rgb, Roles};

/// How strong the ground of a selected row is at most, and where the search for a weaker one ends.
pub(super) const SELECT: (f64, f64) = (0.13, 0.2);
const WEAKEST: f64 = 0.06;
/// How much ink lies over a ground: under the pointer, pressed, the open page, and a selected row
/// under the pointer. Light, then dark.
pub(super) const HOVER: (f64, f64) = (0.06, 0.08);
pub(super) const PRESS: (f64, f64) = (0.1, 0.05);
const OPEN: (f64, f64) = (0.08, 0.1);
const SELECT_HOVER: f64 = 0.04;
/// A face nearer to the colour of the light than this would be taken for it (in OKLab).
pub(super) const NEAR_LIT: f64 = 0.14;

/// The roles that no theme names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Derived {
    /// Words and lines in the accent colour.
    pub(crate) accent: Rgb,
    /// The main button and a switch that is on.
    pub(crate) accent_face: Rgb,
    pub(crate) accent_face_hover: Rgb,
    pub(crate) accent_face_press: Rgb,
    pub(crate) accent_border: Rgb,
    pub(crate) on_accent: Rgb,
    pub(crate) select: Rgb,
    pub(crate) select_hover: Rgb,
    pub(crate) hover: Rgb,
    pub(crate) press: Rgb,
    pub(crate) hover_raise: Rgb,
    pub(crate) press_raise: Rgb,
    pub(crate) hover_mica: Rgb,
    pub(crate) select_mica: Rgb,
}

pub(crate) fn derive(roles: &Roles) -> Derived {
    let is_dark = roles.dark;
    let pick = |(light, dark): (f64, f64)| if is_dark { dark } else { light };
    let of = |name: &str| roles.get(name);
    let (layer, ink, raise, mica) = (of("layer"), of("ink"), of("raise"), of("mica-flat"));

    let text = walk(roles.accent, is_dark, |colour| {
        [layer, mix(layer, colour, pick(SELECT)), of("mica-a")]
            .into_iter()
            .all(|ground| ratio(colour, ground) >= 4.5)
    });
    let (select, select_hover) = selected(roles, text, pick(SELECT));

    let face = walk(roles.accent, is_dark, |colour| {
        let best = ratio(colour, Rgb::BLACK).max(ratio(colour, Rgb::WHITE));
        ratio(colour, layer) >= 3. && best >= 4.5
    });
    let is_like_the_light = near(face, of("lit")) < NEAR_LIT;
    let (face, border) = match (is_like_the_light, is_dark) {
        (false, _) => (face, face),
        (true, false) => (text, text),
        (true, true) => (mix(layer, text, 0.12), text),
    };
    let on = if border != face {
        ink
    } else if ratio(face, Rgb::WHITE) >= 4.5 {
        Rgb::WHITE
    } else {
        Rgb::BLACK
    };
    // Away from the words on it.
    let shade = if on.luminance() > 0.5 {
        Rgb::BLACK
    } else {
        Rgb::WHITE
    };
    Derived {
        accent: text,
        accent_face: face,
        accent_face_hover: mix(face, shade, 0.1),
        accent_face_press: mix(face, shade, 0.2),
        accent_border: border,
        on_accent: on,
        select,
        select_hover,
        hover: mix(layer, ink, pick(HOVER)),
        press: mix(layer, ink, pick(PRESS)),
        hover_raise: mix(raise, ink, pick(HOVER)),
        press_raise: mix(raise, ink, pick(PRESS)),
        hover_mica: mix(mica, ink, pick(HOVER)),
        select_mica: mix(mica, ink, pick(OPEN)),
    }
}

/// The strongest ground of a selected row on which everything can still be read, and the same under
/// the pointer.
fn selected(roles: &Roles, text: Rgb, most: f64) -> (Rgb, Rgb) {
    let of = |name: &str| roles.get(name);
    let (layer, ink) = (of("layer"), of("ink"));
    let tint = if roles.dark { roles.accent } else { text };
    let mut strength = most;
    let mut found = (layer, layer);
    while strength > WEAKEST {
        let ground = mix(layer, tint, strength);
        let hover = mix(ground, ink, SELECT_HOVER);
        found = (ground, hover);
        let shapes = [of("column"), of("slot-edge")];
        if ratio(ink, hover) >= 7.
            && ratio(of("ink-2"), hover) >= 4.5
            && shapes
                .iter()
                .all(|shape| ratio(*shape, ground).min(ratio(*shape, hover)) >= 3.)
            && ratio(text, ground) >= 4.5
        {
            break;
        }
        strength -= 0.01;
    }
    found
}

/// The contrast of WCAG 2.
pub(crate) fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `b` with this opacity over `a`, in sRGB.
fn mix(a: Rgb, b: Rgb, opacity: f64) -> Rgb {
    let over = |at: usize| {
        let (a, b) = (f64::from(a.0[at]), f64::from(b.0[at]));
        (a * (1. - opacity) + b * opacity).round_ties_even() as u8
    };
    Rgb([over(0), over(1), over(2)])
}

/// Moves only the lightness, up in dark themes and down in light ones, until the colour will do.
fn walk(colour: Rgb, up: bool, will_do: impl Fn(Rgb) -> bool) -> Rgb {
    let [mut lightness, a, b] = oklab(colour);
    let (chroma, hue) = (a.hypot(b), b.atan2(a));
    let mut now = colour;
    while !will_do(now) && 0.02 < lightness && lightness < 0.99 {
        lightness += if up { 0.01 } else { -0.01 };
        now = from_oklch(lightness, chroma, hue);
    }
    now
}

fn to_linear(value: f64) -> f64 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(linear: [f64; 3]) -> Rgb {
    Rgb(linear.map(|value| {
        let value = value.clamp(0., 1.);
        let value = if value <= 0.003_130_8 {
            12.92 * value
        } else {
            1.055 * value.powf(1. / 2.4) - 0.055
        };
        (value.clamp(0., 1.) * 255.).round_ties_even() as u8
    }))
}

impl Rgb {
    const BLACK: Self = Self([0; 3]);
    const WHITE: Self = Self([255; 3]);

    fn linear(self) -> [f64; 3] {
        self.0.map(|value| to_linear(f64::from(value) / 255.))
    }

    fn luminance(self) -> f64 {
        times(self.linear(), [0.2126, 0.7152, 0.0722])
    }
}

fn times(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The colour in OKLab (Björn Ottosson, 2020): there the distance of two colours is about as large as
/// people see it.
fn oklab(colour: Rgb) -> [f64; 3] {
    let linear = colour.linear();
    let cones = [
        [0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9],
        [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
        [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
    ]
    .map(|row| times(linear, row).cbrt());
    [
        [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
        [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
        [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
    ]
    .map(|row| times(cones, row))
}

/// The colour with this lightness, chroma and hue. If a screen cannot show it, with less chroma.
fn from_oklch(lightness: f64, mut chroma: f64, hue: f64) -> Rgb {
    loop {
        let (a, b) = (chroma * hue.cos(), chroma * hue.sin());
        let cones = [
            [0.396_337_777_4, 0.215_803_757_3],
            [-0.105_561_345_8, -0.063_854_172_8],
            [-0.089_484_177_5, -1.291_485_548_0],
        ]
        .map(|[of_a, of_b]| (lightness + of_a * a + of_b * b).powi(3));
        let linear = [
            [4.076_741_662_1, -3.307_711_591_3, 0.230_969_929_2],
            [-1.268_438_004_6, 2.609_757_401_1, -0.341_319_396_5],
            [-0.004_196_086_3, -0.703_418_614_7, 1.707_614_701_0],
        ]
        .map(|row| times(cones, row));
        let can_be_shown = linear
            .iter()
            .all(|value| (-0.0005..=1.0005).contains(value));
        if can_be_shown || chroma <= 0. {
            return from_linear(linear);
        }
        chroma = (chroma - 0.004).max(0.);
    }
}

/// What people without green or without red cones see (Machado, Oliveira and Fernandes, 2009, at full
/// severity, on linear values).
const COLOUR_BLIND: [[[f64; 3]; 3]; 2] = [
    [
        [0.367_322, 0.860_646, -0.227_968],
        [0.280_085, 0.672_501, 0.047_413],
        [-0.011_820, 0.042_940, 0.968_881],
    ],
    [
        [0.152_286, 1.052_583, -0.204_868],
        [0.114_503, 0.786_281, 0.099_216],
        [-0.003_882, -0.048_116, 1.051_998],
    ],
];

/// How far apart two colours are for whoever sees them as the most alike.
fn near(a: Rgb, b: Rgb) -> f64 {
    let distance = |a: Rgb, b: Rgb| {
        let (a, b) = (oklab(a), oklab(b));
        let apart = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        times(apart, apart).sqrt()
    };
    COLOUR_BLIND
        .iter()
        .map(|eye| {
            let seen = |colour: Rgb| from_linear(eye.map(|row| times(colour.linear(), row)));
            distance(seen(a), seen(b))
        })
        .fold(distance(a, b), f64::min)
}
