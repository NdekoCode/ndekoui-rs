use std::ops::{BitOr, BitOrAssign};

/// What a transition glides. The rest jumps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moves(u16);

impl Moves {
    pub const NONE: Self = Self(0);
    /// Text, background, border, underline, gradient stops, svg fill and stroke.
    pub const COLORS: Self = Self(1);
    pub const OPACITY: Self = Self(1 << 1);
    /// Width, height, insets, margins, paddings, gaps, corners, font size, svg dashes.
    pub const SIZE: Self = Self(1 << 2);
    /// Translate, scale, rotate, blur.
    pub const MOVE: Self = Self(1 << 3);
    /// Shadows, rings and outlines: `box-shadow` on the web.
    pub const SHADOW: Self = Self(1 << 4);
    pub const ALL: Self = Self(0b1_1111);
    /// The properties of Tailwind's plain `transition`.
    pub const USUAL: Self = Self(0b1_1011);

    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Reduced motion: colours and opacity still glide, nothing travels.
    pub(crate) fn still(self) -> Self {
        let travels = Self::SIZE.0 | Self::MOVE.0;
        Self(self.0 & !travels)
    }
}

impl BitOr for Moves {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for Moves {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}
