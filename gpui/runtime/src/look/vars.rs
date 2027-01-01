use gpui::{DefiniteLength, Hsla, Length, Pixels, Rems, Rgba, Window, px};

use super::env::{self, Frame};
use crate::paint::transparent;

const PERCENT: f32 = 100.0;

/// The value of a CSS variable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Var {
    Color(Hsla),
    Length(Length),
    Number(f32),
}

impl From<Hsla> for Var {
    fn from(color: Hsla) -> Self {
        Self::Color(color)
    }
}

impl From<Rgba> for Var {
    fn from(color: Rgba) -> Self {
        Self::Color(color.into())
    }
}

impl From<Pixels> for Var {
    fn from(length: Pixels) -> Self {
        Self::Length(length.into())
    }
}

impl From<Rems> for Var {
    fn from(length: Rems) -> Self {
        Self::Length(length.into())
    }
}

impl From<DefiniteLength> for Var {
    fn from(length: DefiniteLength) -> Self {
        Self::Length(length.into())
    }
}

impl From<Length> for Var {
    fn from(length: Length) -> Self {
        Self::Length(length)
    }
}

impl From<f32> for Var {
    fn from(number: f32) -> Self {
        Self::Number(number)
    }
}

pub(crate) type VarList = Vec<(&'static str, Var)>;

/// What an element can read when it is laid out: the variables above it, its text, its container.
pub struct Vars<'a> {
    pub(crate) own: &'a VarList,
    pub(crate) frame: Option<&'a Frame>,
    pub(crate) color: Hsla,
    pub(crate) font_size: Pixels,
    pub(crate) line_height: Pixels,
    pub(crate) rem: Pixels,
    pub(crate) container: Pixels,
}

impl<'a> Vars<'a> {
    pub(crate) fn new(own: &'a VarList, frame: Option<&'a Frame>, window: &Window) -> Self {
        let text = window.text_style();
        let rem = window.rem_size();
        let container = env::container_width(frame, None);
        let window_width = window.viewport_size().width;
        Self {
            own,
            frame,
            color: text.color,
            font_size: text.font_size.to_pixels(rem),
            line_height: text.line_height_in_pixels(rem),
            rem,
            container: container.unwrap_or(window_width),
        }
    }

    pub fn get(&self, name: &str) -> Option<Var> {
        let own = self.own.iter().rev().find(|(key, _)| *key == name);
        if let Some((_, value)) = own {
            return Some(*value);
        }
        let mut frame = self.frame;
        while let Some(current) = frame {
            let found = current.vars.iter().rev().find(|(key, _)| *key == name);
            if let Some((_, value)) = found {
                return Some(*value);
            }
            frame = current.parent.as_deref();
        }
        None
    }

    pub fn color(&self, name: &str) -> Hsla {
        self.color_or(name, transparent())
    }

    pub fn color_or(&self, name: &str, fallback: Hsla) -> Hsla {
        match self.get(name) {
            Some(Var::Color(color)) => color,
            _ => fallback,
        }
    }

    pub fn px(&self, name: &str) -> Pixels {
        self.px_or(name, px(0.0))
    }

    /// A share of the parent is not a length by itself: it gives the fallback.
    pub fn px_or(&self, name: &str, fallback: Pixels) -> Pixels {
        match self.get(name) {
            Some(Var::Length(Length::Definite(DefiniteLength::Absolute(length)))) => {
                length.to_pixels(self.rem)
            }
            Some(Var::Number(number)) => px(number),
            _ => fallback,
        }
    }

    /// The length as it was written, a share of the parent included.
    pub fn length(&self, name: &str) -> Length {
        match self.get(name) {
            Some(Var::Length(length)) => length,
            Some(Var::Number(number)) => px(number).into(),
            _ => Length::Auto,
        }
    }

    pub fn number(&self, name: &str) -> f32 {
        self.number_or(name, 0.0)
    }

    pub fn number_or(&self, name: &str, fallback: f32) -> f32 {
        match self.get(name) {
            Some(Var::Number(number)) => number,
            _ => fallback,
        }
    }

    /// `currentcolor`: the text colour around the element.
    pub fn current(&self) -> Hsla {
        self.color
    }

    pub fn em(&self, share: f32) -> Pixels {
        self.font_size * share
    }

    pub fn lh(&self, share: f32) -> Pixels {
        self.line_height * share
    }

    /// Percent of the nearest container's width.
    pub fn cqw(&self, percent: f32) -> Pixels {
        self.container * (percent / PERCENT)
    }

    /// The parent's corner, for `rounded-[inherit]`.
    pub fn radius(&self) -> Pixels {
        env::parent_radius()
    }
}

/// Percent of the window's width.
pub fn vw(percent: f32) -> Pixels {
    env::window_size().width * (percent / PERCENT)
}

/// Percent of the window's height.
pub fn vh(percent: f32) -> Pixels {
    env::window_size().height * (percent / PERCENT)
}
