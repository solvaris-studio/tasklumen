//! The colours that a theme names: 24 roles and its accent colour (`system.md` 3.1). Our own themes in
//! `tokens.json` and the files that people share have the same ones.

/// A colour of 8 bits a channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rgb(pub(crate) [u8; 3]);

impl Rgb {
    /// `#RRGGBB`, and nothing else.
    pub(crate) fn read(hex: &str) -> Option<Self> {
        let digits = hex.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        let [_, r, g, b] = value.to_be_bytes();
        Some(Self([r, g, b]))
    }

    pub(crate) fn write(self) -> String {
        let [r, g, b] = self.0;
        format!("#{r:02X}{g:02X}{b:02X}")
    }
}

impl From<Rgb> for gpui_kit::Hsla {
    fn from(Rgb([r, g, b]): Rgb) -> Self {
        gpui_kit::rgb(u32::from_be_bytes([0, r, g, b])).into()
    }
}

/// The name of the accent colour in a file. It comes before the roles.
pub(crate) const ACCENT: &str = "accent";

/// The roles, as the files name them.
pub(crate) const ROLES: [&str; 24] = [
    "mica-a",
    "mica-b",
    "mica-flat",
    "layer",
    "well",
    "raise",
    "ink",
    "ink-2",
    "ink-3",
    "ink-off",
    "rule",
    "rule-strong",
    "control-edge",
    "column",
    "column-2",
    "lit",
    "lit-edge",
    "slot",
    "slot-edge",
    "tile-1",
    "tile-2",
    "tile-3",
    "critical",
    "shadow",
];

/// The colours of one theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Roles {
    pub(crate) dark: bool,
    pub(crate) accent: Rgb,
    colours: [Rgb; ROLES.len()],
}

impl Roles {
    /// Asks for every colour by its name. The first that is not there is the error.
    pub(crate) fn from_fn(
        dark: bool,
        mut colour: impl FnMut(&'static str) -> Option<Rgb>,
    ) -> Result<Self, &'static str> {
        let accent = colour(ACCENT).ok_or(ACCENT)?;
        let mut colours = [accent; ROLES.len()];
        for (place, name) in colours.iter_mut().zip(ROLES) {
            *place = colour(name).ok_or(name)?;
        }
        Ok(Self {
            dark,
            accent,
            colours,
        })
    }

    /// The colour of a role of [`ROLES`]. Any other name is the accent colour.
    pub(crate) fn get(&self, name: &str) -> Rgb {
        let at = ROLES.iter().position(|role| *role == name);
        at.map_or(self.accent, |at| self.colours[at])
    }

    pub(crate) fn set(&mut self, name: &str, colour: Rgb) {
        match ROLES.iter().position(|role| *role == name) {
            Some(at) => self.colours[at] = colour,
            None => self.accent = colour,
        }
    }

    /// Every name with its colour, the accent first.
    pub(crate) fn all(&self) -> impl Iterator<Item = (&'static str, Rgb)> + '_ {
        let roles = ROLES.into_iter().zip(self.colours);
        std::iter::once((ACCENT, self.accent)).chain(roles)
    }
}
