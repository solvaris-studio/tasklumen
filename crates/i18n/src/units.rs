//! Numbers with their unit, in the way of one language (`system.md` 16).

const MB: f64 = 1024. * 1024.;

/// How numbers look in a language. The digits are 0 to 9 in all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    /// "4.1 GB", "25%": English, Hebrew, Chinese and Japanese.
    Point,
    /// "4,1 GB", "25%": Spanish and Portuguese.
    Comma,
    /// "4,1 GB", "25 %": German, French and Russian. The space before "%" does not break.
    CommaSpace,
}

impl Units {
    /// A number with this many decimals and the decimal mark of the language: "4.1", "4,1".
    pub fn number(self, value: f64, decimals: usize) -> String {
        let text = format!("{value:.decimals$}");
        match self {
            Self::Point => text,
            Self::Comma | Self::CommaSpace => text.replace('.', ","),
        }
    }

    /// A percentage, from 0 to 100: "12.5%", "12,5 %".
    pub fn percent(self, value: f64, decimals: usize) -> String {
        let number = self.number(value, decimals);
        match self {
            Self::Point | Self::Comma => format!("{number}%"),
            Self::CommaSpace => format!("{number}\u{A0}%"),
        }
    }

    /// From 1,000 MB on, in GB with one decimal.
    pub fn bytes(self, bytes: u64) -> String {
        let mb = bytes as f64 / MB;
        if mb >= 999.5 {
            format!("{} GB", self.number(mb / 1024., 1))
        } else if mb >= 1. {
            format!("{mb:.0} MB")
        } else {
            format!("{:.0} KB", (bytes as f64 / 1024.).ceil())
        }
    }

    /// Bytes per second.
    pub fn speed(self, speed: f32) -> String {
        format!("{}/s", self.bytes(speed.max(0.) as u64))
    }

    /// Bits per second, as Windows shows the speed of a network.
    pub fn bits(self, bits: f32) -> String {
        let bits = f64::from(bits.max(0.));
        let (value, unit) = if bits >= 999.5e6 {
            (bits / 1e9, "Gbps")
        } else if bits >= 999.5e3 {
            (bits / 1e6, "Mbps")
        } else {
            (bits / 1e3, "Kbps")
        };
        let decimals = if value < 9.95 { 1 } else { 0 };
        format!("{} {unit}", self.number(value, decimals))
    }

    /// A share from 0 to 1.
    pub fn share(self, share: f32) -> String {
        self.percent(f64::from(share) * 100., 0)
    }

    /// Milliseconds.
    pub fn latency(self, ms: f32) -> String {
        let decimals = if ms < 9.95 { 1 } else { 0 };
        format!("{} ms", self.number(f64::from(ms), decimals))
    }
}
