//! A look with its states becomes a plain one, for the element as it is now.

use std::mem::Discriminant;

use gpui::{
    DefiniteLength, Pixels, Refineable, SharedString, TextStyleRefinement, Window, px, relative,
};

use super::env::{self, Frame, Live, Peer, Peers, Spot};
use super::vars::Vars;
use super::when::{State, When};
use super::{Animation, Body, Look, Pose, Rule, STARTING};
use crate::theme::theme;
use crate::time::now_ms;

/// What decides which states of a look apply.
pub(crate) struct Facts<'a> {
    pub live: Option<&'a Live>,
    pub spot: Option<&'a Spot>,
    pub frame: Option<&'a Frame>,
    pub peers: Option<&'a Peers>,
    pub data: &'a [SharedString],
    pub is_empty: bool,
    pub is_still: bool,
    pub window_width: f32,
    pub is_dark: bool,
}

fn carries(data: &[SharedString], name: &str) -> bool {
    data.iter().any(|own| own == name)
}

/// A text field shows its focus after a click too, as on the web: it says so in its data.
fn says_focus(state: State, data: &[SharedString]) -> bool {
    state == State::FocusVisible && carries(data, "focus-visible")
}

impl Facts<'_> {
    fn is(&self, state: State) -> bool {
        if state == State::Empty {
            return self.is_empty;
        }
        let from_place = self.spot.is_some_and(|spot| spot.is(state));
        let from_life = self.live.is_some_and(|live| live.is(state));
        from_place || from_life || says_focus(state, self.data)
    }

    fn group_is(&self, name: &str, state: State) -> bool {
        let Some(group) = env::group(self.frame, name) else {
            return false;
        };
        if state == State::Empty {
            return group.is_empty;
        }
        let from_place = group.spot.as_ref().is_some_and(|spot| spot.is(state));
        let from_life = group.live.as_ref().is_some_and(|live| live.is(state));
        from_place || from_life || says_focus(state, &group.data)
    }

    /// `open`, `has-checked`, `hover`: what a group says, what it holds, how it is.
    fn group_has(&self, name: &str, data: &str) -> bool {
        let Some(group) = env::group(self.frame, name) else {
            return false;
        };
        if carries(&group.data, data) {
            return true;
        }
        if let Some(state) = State::named(data) {
            return self.group_is(name, state);
        }
        let Some(held) = data.strip_prefix("has-") else {
            return false;
        };
        group.live.as_ref().is_some_and(|live| hears(live, held))
    }

    fn peer(&self, name: &str, test: impl Fn(&Peer) -> bool) -> bool {
        self.peers.is_some_and(|peers| {
            let peers = peers.borrow();
            let mut named = peers.iter().filter(|peer| peer.name == name);
            named.any(test)
        })
    }

    fn container_width(&self, name: Option<&str>) -> f32 {
        let width = env::container_width(self.frame, name);
        width.map_or(self.window_width, f32::from)
    }

    fn holds(&self, when: &When) -> bool {
        match when {
            When::Always => true,
            When::State(state) => self.is(*state),
            When::NotState(state) => !self.is(*state),
            When::Data(name) => carries(self.data, name),
            When::NotData(name) => !carries(self.data, name),
            When::HasData(name) => self.live.is_some_and(|live| hears(live, name)),
            When::HasFocusVisible => self.live.is_some_and(|live| {
                let is_by_keyboard = live.focus_within.get() && live.by_keyboard.get();
                is_by_keyboard || hears(live, "focus-visible")
            }),
            When::InData(name) => env::is_in_data(self.frame, name),
            When::NotInData(name) => !env::is_in_data(self.frame, name),
            When::Group(name, state) => self.group_is(name, *state),
            When::GroupData(name, data) => self.group_has(name, data),
            When::Peer(name, state) => self.peer(name, |peer| {
                let from_life = peer.live.as_ref().is_some_and(|live| live.is(*state));
                from_life || says_focus(*state, &peer.data)
            }),
            When::PeerData(name, data) => self.peer(name, |peer| carries(&peer.data, data)),
            When::FromChild(number) => self.spot.is_some_and(|spot| spot.index + 1 >= *number),
            When::Dark => self.is_dark,
            When::Light => !self.is_dark,
            When::MotionReduce => self.is_still,
            When::MotionSafe => !self.is_still,
            When::FromWidth(width) => self.window_width >= *width,
            When::BelowWidth(width) => self.window_width < *width,
            When::AtContainer(name, width) => self.container_width(name.as_deref()) >= *width,
            When::BelowContainer(name, width) => self.container_width(name.as_deref()) < *width,
        }
    }
}

fn hears(live: &Live, name: &str) -> bool {
    carries(&live.heard.borrow(), name)
}

/// The look with the states that apply merged in, and no state left.
pub(crate) fn resolve(look: Look, facts: &Facts, window: &Window) -> Look {
    let mut plain = Look::new();
    lay(look, facts, window, &mut plain);
    let is_starting = carries(facts.data, STARTING);
    if is_starting {
        let starting = plain
            .parts
            .as_ref()
            .and_then(|parts| parts.starting.clone());
        if let Some(starting) = starting {
            lay(starting, facts, window, &mut plain);
        }
    }
    paint_bare_borders(&mut plain);
    plain
}

fn lay(mut look: Look, facts: &Facts, window: &Window, plain: &mut Look) {
    let rules = std::mem::take(&mut look.rules);
    plain.merge(look);
    let text = text_ahead(plain, &rules, facts);
    for rule in rules {
        if !facts.holds(&rule.when) {
            continue;
        }
        match rule.body {
            Body::Look(look) => lay(look, facts, window, plain),
            Body::Late(build) => {
                let vars = Vars::new(&plain.vars, facts.frame, window);
                let vars = vars.with_text(&text, window);
                let look = build(Look::new(), &vars);
                lay(look, facts, window, plain);
            }
        }
    }
}

/// The colour and the size of the text once every rule is read: `currentColor` and `em` mean the
/// last ones, wherever they are written.
fn text_ahead(plain: &Look, rules: &[Rule], facts: &Facts) -> TextStyleRefinement {
    let mut text = plain.style.text.clone();
    for rule in rules {
        let Body::Look(look) = &rule.body else {
            continue;
        };
        if facts.holds(&rule.when) {
            text.refine(&look.style.text);
        }
    }
    text
}

/// The stylesheet gives every border the theme's colour until a class says another one.
fn paint_bare_borders(look: &mut Look) {
    let style = &mut look.style;
    let widths = &style.border_widths;
    let sides = [widths.top, widths.right, widths.bottom, widths.left];
    let is_visible = |width: gpui::AbsoluteLength| width.to_pixels(px(1.0)) > px(0.0);
    let has_border = sides.into_iter().flatten().any(is_visible);
    if has_border {
        style.border_color.get_or_insert(theme().border);
    }
}

/// What an element starts from reads the variables of the element itself.
fn with_vars_of(plain: &Look, starting: Look) -> Look {
    let mut whole = Look::new();
    whole.vars = plain.vars.clone();
    whole.merge(starting);
    whole
}

/// The look as it is drawn now: its states, its transitions and its animation.
pub(crate) fn settle(look: Look, facts: &Facts, window: &Window) -> (Look, bool) {
    let mut plain = resolve(look, facts, window);
    let Some(live) = facts.live else {
        color_lines(&mut plain);
        return (plain, false);
    };
    let starting = plain.parts.as_mut().and_then(|parts| parts.starting.take());
    let starting = starting.map(|starting| {
        let starting = with_vars_of(&plain, starting);
        resolve(starting, facts, window)
    });
    if facts.is_still {
        let moves = plain.extra.moves.unwrap_or_default();
        plain.extra.moves = Some(moves.still());
    }
    let now = now_ms();
    let inherited = window.text_style().color;
    let rem = window.rem_size();
    let mut glides = live.glides.borrow_mut();
    let is_gliding = glides.step(&mut plain, starting.as_ref(), inherited, now, rem);
    let is_unmeasured = facts.frame.is_some_and(|frame| frame.is_unmeasured);
    if is_unmeasured {
        glides.forget();
    }
    let is_playing = play(&mut plain, live, facts.is_still, now, rem);
    color_lines(&mut plain);
    (plain, is_gliding || is_playing)
}

/// Gives its colour to the line under the text and to the one through it.
pub(super) fn color_lines(look: &mut Look) {
    let Some(color) = look.extra.decoration_color else {
        return;
    };
    let text = &mut look.style.text;
    if let Some(underline) = &mut text.underline {
        underline.color = Some(color);
    }
    if let Some(strikethrough) = &mut text.strikethrough {
        strikethrough.color = Some(color);
    }
}

/// An animation under way.
#[derive(Clone, Copy)]
pub(crate) struct Playing {
    kind: Discriminant<Animation>,
    start: f64,
    paused_at: Option<f64>,
}

/// Adds the pose of the animation to the look. Says whether it still moves.
fn play(look: &mut Look, live: &Live, is_still: bool, now: f64, rem: Pixels) -> bool {
    let animation = look.extra.animation.unwrap_or_default();
    let is_stopped = is_still && !animation.always_runs();
    let keyframes = animation.keyframes().filter(|_| !is_stopped);
    let Some(keyframes) = keyframes else {
        live.playing.set(None);
        return false;
    };
    let kind = std::mem::discriminant(&animation);
    let known = live.playing.get().filter(|playing| playing.kind == kind);
    let mut playing = known.unwrap_or(Playing {
        kind,
        start: now,
        paused_at: None,
    });
    let is_paused = look.extra.is_paused.unwrap_or(false);
    match (is_paused, playing.paused_at) {
        (true, None) => playing.paused_at = Some(now),
        (false, Some(paused_at)) => {
            playing.start += now - paused_at;
            playing.paused_at = None;
        }
        _ => {}
    }
    live.playing.set(Some(playing));

    let delay = look.extra.animation_delay.unwrap_or_default() as f64;
    let ms = look.extra.animation_ms.unwrap_or(keyframes.ms);
    let shown_at = playing.paused_at.unwrap_or(now);
    let (pose, is_moving) = keyframes.at(shown_at - playing.start - delay, ms);
    pose.apply(look, rem);
    is_moving && !is_paused
}

/// Adds a share of the element's size to a move.
fn shifted(
    length: &mut Option<DefiniteLength>,
    offset: &mut Option<Pixels>,
    share: f32,
    rem: Pixels,
) {
    let before = length.unwrap_or_default();
    let share_before = match before {
        DefiniteLength::Fraction(share) => share,
        DefiniteLength::Absolute(length) => {
            let room = offset.unwrap_or_default();
            *offset = Some(room + length.to_pixels(rem));
            0.0
        }
    };
    *length = Some(relative(share_before + share));
}

impl Pose {
    fn apply(self, look: &mut Look, rem: Pixels) {
        let is_at_rest = self == Self::REST;
        if is_at_rest {
            return;
        }
        let style = &mut look.style;
        let extra = &mut look.extra;
        style.opacity = Some(style.opacity.unwrap_or(1.0) * self.opacity);
        shifted(&mut extra.x, &mut extra.x_offset, self.x_share, rem);
        shifted(&mut extra.y, &mut extra.y_offset, self.y_share, rem);
        extra.x_offset = Some(extra.x_offset.unwrap_or_default() + px(self.x));
        extra.y_offset = Some(extra.y_offset.unwrap_or_default() + px(self.y));
        extra.scale_x = Some(extra.scale_x.unwrap_or(1.0) * self.scale);
        extra.scale_y = Some(extra.scale_y.unwrap_or(1.0) * self.scale);
        extra.rotate = Some(extra.rotate.unwrap_or_default() + self.rotate);
        extra.blur = Some(extra.blur.unwrap_or_default() + self.blur);
    }
}
