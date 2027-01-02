use gpui::{
    DefiniteLength, Hsla, Length, Pixels, Refineable, Rems, Rgba, TextStyleRefinement, Window, px,
};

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

impl From<usize> for Var {
    fn from(number: usize) -> Self {
        Self::Number(number as f32)
    }
}

impl From<f32> for Var {
    fn from(number: f32) -> Self {
        Self::Number(number)
    }
}

/// A colour variable of the element being drawn or of one above it. Known while GPUI lays out and paints.
pub fn color_var(name: &str, fallback: Hsla) -> Hsla {
    let mut frame = env::frame();
    while let Some(current) = frame {
        let found = current.vars.iter().rev().find(|(key, _)| *key == name);
        if let Some((_, Var::Color(color))) = found {
            return *color;
        }
        frame = current.parent.clone();
    }
    fallback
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

    /// `em`, `lh` and `currentcolor` read the text of the element itself once it has one.
    pub(crate) fn with_text(self, own: &TextStyleRefinement, window: &Window) -> Self {
        let mut text = window.text_style();
        text.refine(own);
        Self {
            color: text.color,
            font_size: text.font_size.to_pixels(self.rem),
            line_height: text.line_height_in_pixels(self.rem),
            ..self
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

    /// `currentcolor`.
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
