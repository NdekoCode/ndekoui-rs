use gpui::{DefiniteLength, Pixels, Size, Styled, px, relative};
use ndekoui_core::motion::{Length, Target, Transition};

use super::course::{Course, mixed};
use crate::look::Look;

const OPACITY: usize = 0;
const BLUR: usize = 1;
const X: usize = 2;
const Y: usize = 3;
/// A move told as a share of the element's own size, as `translateY(100%)` is.
const X_SHARE: usize = 4;
const Y_SHARE: usize = 5;
const SCALE: usize = 6;
const ROTATE: usize = 7;
pub(super) const HEIGHT: usize = 8;
pub(super) const WIDTH: usize = 9;
const PADDING_TOP: usize = 10;
const PADDING_BOTTOM: usize = 11;
const COUNT: usize = 12;

const PERCENT: f64 = 100.0;

/// Everything a motion can move, at one moment. `None` leaves the element as its look draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pose {
    values: [Option<f64>; COUNT],
    pub clips: bool,
}

impl Pose {
    /// `natural` is the size an `Auto` length stands for. Without it `Auto` stays unset.
    pub fn of(target: &Target, natural: Option<Size<Pixels>>) -> Self {
        let mut pose = Self::default();
        let natural_height = natural.map(|size| f64::from(size.height));
        let natural_width = natural.map(|size| f64::from(size.width));
        pose.values[OPACITY] = target.opacity;
        pose.values[BLUR] = target.blur;
        pose.values[X] = target.x;
        pose.values[Y] = target.y;
        pose.values[SCALE] = target.scale;
        pose.values[HEIGHT] = length_of(target.height, natural_height);
        pose.values[WIDTH] = length_of(target.width, natural_width);
        pose.values[PADDING_TOP] = target.padding_top;
        pose.values[PADDING_BOTTOM] = target.padding_bottom;
        for (property, value) in target.css {
            pose.read_css(property, value);
        }
        pose
    }

    /// What the element keeps once it is at rest: `rest_css` replaces what `css` said.
    pub fn at_rest(target: &Target) -> Self {
        let mut pose = Self::of(target, None);
        for (property, value) in target.rest_css {
            pose.read_css(property, value);
        }
        pose
    }

    pub fn get(&self, channel: usize) -> Option<f64> {
        self.values[channel]
    }

    pub fn set(&mut self, channel: usize, value: Option<f64>) {
        self.values[channel] = value;
    }

    fn read_css(&mut self, property: &str, value: &str) {
        match property {
            "overflow" => self.clips = value == "hidden",
            "opacity" => self.values[OPACITY] = value.parse().ok(),
            "filter" | "transform" => self.read_functions(value),
            _ => {}
        }
    }

    fn read_functions(&mut self, text: &str) {
        for function in text.split(')') {
            let Some((name, amount)) = function.trim().split_once('(') else {
                continue;
            };
            let is_share = amount.ends_with('%');
            let unit_start = amount.find(|character: char| character.is_ascii_alphabetic());
            let digits = &amount[..unit_start.unwrap_or(amount.len())];
            let number = digits.trim_end_matches('%').parse::<f64>().ok();
            let share = number.map(|percent| percent / PERCENT);
            match name {
                "translateX" if is_share => self.values[X_SHARE] = share,
                "translateY" if is_share => self.values[Y_SHARE] = share,
                "translateX" => self.values[X] = number,
                "translateY" => self.values[Y] = number,
                "scale" => self.values[SCALE] = number,
                "rotate" => self.values[ROTATE] = number,
                "blur" => self.values[BLUR] = number,
                _ => {}
            }
        }
    }

    pub fn look(&self) -> Look {
        let mut look = Look::new();
        if let Some(opacity) = self.values[OPACITY] {
            let opacity = opacity.clamp(0.0, 1.0);
            look = look.opacity(opacity as f32);
        }
        if let Some(across) = self.shift(X, X_SHARE) {
            look = look.translate_x(across);
        }
        if let Some(down) = self.shift(Y, Y_SHARE) {
            look = look.translate_y(down);
        }
        if let Some(scale) = self.values[SCALE] {
            look = look.scale(scale.max(0.0) as f32);
        }
        if let Some(degrees) = self.values[ROTATE] {
            look = look.rotate(degrees as f32);
        }
        if let Some(blur) = self.values[BLUR] {
            look = look.blur(length(blur));
        }
        if let Some(height) = self.values[HEIGHT] {
            look = look.h(length(height));
        }
        if let Some(width) = self.values[WIDTH] {
            look = look.w(length(width));
        }
        if let Some(padding) = self.values[PADDING_TOP] {
            look = look.pt(length(padding));
        }
        if let Some(padding) = self.values[PADDING_BOTTOM] {
            look = look.pb(length(padding));
        }
        if self.clips {
            look = look.overflow_hidden();
        }
        look
    }

    fn shift(&self, pixels_channel: usize, share_channel: usize) -> Option<DefiniteLength> {
        if let Some(share) = self.values[share_channel] {
            return Some(relative(share as f32));
        }
        let shift = self.values[pixels_channel]?;
        Some(pixels(shift).into())
    }
}

fn length_of(length: Option<Length>, natural: Option<f64>) -> Option<f64> {
    match length? {
        Length::Px(pixels) => Some(pixels),
        Length::Auto => natural,
    }
}

pub(super) fn pixels(value: f64) -> Pixels {
    px(value as f32)
}

/// A spring can pass under zero, a length cannot.
fn length(value: f64) -> Pixels {
    pixels(value.max(0.0))
}

fn rest_of(channel: usize) -> Option<f64> {
    match channel {
        OPACITY | SCALE => Some(1.0),
        HEIGHT | WIDTH | PADDING_TOP | PADDING_BOTTOM => None,
        _ => Some(0.0),
    }
}

/// The three speeds of a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Courses {
    pub opacity: Course,
    pub filter: Course,
    pub place: Course,
}

impl Courses {
    pub fn of(target: &Target, transition: &Transition, delay: f64) -> Self {
        let own = target.opacity_transition.as_ref();
        let place = Course::delayed(transition, delay);
        Self {
            opacity: Course::delayed(own.unwrap_or(transition), delay),
            filter: place,
            place,
        }
    }

    fn of_channel(&self, channel: usize) -> &Course {
        match channel {
            OPACITY => &self.opacity,
            BLUR => &self.filter,
            _ => &self.place,
        }
    }

    fn are_over(&self, elapsed_ms: f64) -> bool {
        let is_faded = self.opacity.is_over(elapsed_ms);
        let is_filtered = self.filter.is_over(elapsed_ms);
        let is_placed = self.place.is_over(elapsed_ms);
        is_faded && is_filtered && is_placed
    }
}

/// A move from one pose to another, as CSS transitions do it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    pub from: Pose,
    pub to: Pose,
    pub courses: Courses,
    pub started_at: f64,
}

impl Run {
    pub fn pose_at(&self, now: f64) -> Pose {
        let elapsed_ms = now - self.started_at;
        let mut pose = self.to;
        for channel in 0..COUNT {
            let Some(to) = self.to.values[channel] else {
                continue;
            };
            let from = self.from.values[channel].or(rest_of(channel));
            let share = self.courses.of_channel(channel).share(elapsed_ms);
            pose.values[channel] = Some(mixed(from.unwrap_or(to), to, share));
        }
        pose
    }

    pub fn is_over(&self, now: f64) -> bool {
        self.courses.are_over(now - self.started_at)
    }

    /// The part of the move already done, whatever moves.
    pub fn share_at(&self, now: f64) -> f64 {
        self.courses.place.share(now - self.started_at)
    }
}
