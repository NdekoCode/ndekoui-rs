//! The states of a look: each method gives the part that applies in one of them.

use gpui::{Pixels, SharedString, StyleRefinement, Styled};

use super::when::{State, When};
use super::{Body, DISABLED, ENDING, Look, Vars};

const SM: f32 = 640.0;
const MD: f32 = 768.0;
const LG: f32 = 1024.0;
const XL: f32 = 1280.0;
const XL2: f32 = 1536.0;

/// One method for each state that is only a condition.
macro_rules! states {
    ($($name:ident: $when:expr,)*) => {
        $(pub fn $name(self, build: impl FnOnce(Self) -> Self) -> Self {
            self.rule($when, build)
        })*
    };
}

macro_rules! group_states {
    ($($name:ident: $kind:ident $state:ident,)*) => {
        $(pub fn $name(self, name: impl Into<SharedString>, build: impl FnOnce(Self) -> Self) -> Self {
            self.rule(When::$kind(name.into(), State::$state), build)
        })*
    };
}

impl Look {
    pub(crate) fn rule(mut self, when: When, build: impl FnOnce(Self) -> Self) -> Self {
        let look = build(Self::new());
        let needs_memory = matches!(
            when,
            When::State(_)
                | When::NotState(_)
                | When::HasData(_)
                | When::HasFocusVisible
                | When::AtContainer(..)
                | When::BelowContainer(..)
        );
        self.is_live |= needs_memory || look.is_live;
        let hears_inside = matches!(when, When::HasData(_) | When::HasFocusVisible);
        self.reads_descendants |= look.reads_descendants || hears_inside;
        self.push_rule(when, Body::Look(look));
        self
    }

    states! {
        hover: When::State(State::Hover),
        active: When::State(State::Active),
        focus: When::State(State::Focus),
        focus_visible: When::State(State::FocusVisible),
        focus_within: When::State(State::FocusWithin),
        first: When::State(State::First),
        not_first: When::NotState(State::First),
        last: When::State(State::Last),
        not_last: When::NotState(State::Last),
        odd: When::State(State::Odd),
        even: When::State(State::Even),
        empty: When::State(State::Empty),
        disabled: When::Data(DISABLED.into()),
        enabled: When::NotData(DISABLED.into()),
        ending: When::Data(ENDING.into()),
        has_focus_visible: When::HasFocusVisible,
        dark: When::Dark,
        light: When::Light,
        motion_reduce: When::MotionReduce,
        motion_safe: When::MotionSafe,
        sm: When::FromWidth(SM),
        md: When::FromWidth(MD),
        lg: When::FromWidth(LG),
        xl: When::FromWidth(XL),
        xl2: When::FromWidth(XL2),
        max_sm: When::BelowWidth(SM),
        max_md: When::BelowWidth(MD),
        max_lg: When::BelowWidth(LG),
        max_xl: When::BelowWidth(XL),
    }

    group_states! {
        group_hover: Group Hover,
        group_active: Group Active,
        group_focus: Group Focus,
        group_focus_visible: Group FocusVisible,
        group_focus_within: Group FocusWithin,
        peer_hover: Peer Hover,
        peer_focus: Peer Focus,
        peer_focus_visible: Peer FocusVisible,
    }

    pub fn from_width(self, width: impl Into<Pixels>, build: impl FnOnce(Self) -> Self) -> Self {
        self.rule(When::FromWidth(f32::from(width.into())), build)
    }

    pub fn below_width(self, width: impl Into<Pixels>, build: impl FnOnce(Self) -> Self) -> Self {
        self.rule(When::BelowWidth(f32::from(width.into())), build)
    }

    /// When the nearest container is at least this wide.
    pub fn at_container(self, width: impl Into<Pixels>, build: impl FnOnce(Self) -> Self) -> Self {
        self.rule(When::AtContainer(None, f32::from(width.into())), build)
    }

    pub fn below_container(
        self,
        width: impl Into<Pixels>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::BelowContainer(None, f32::from(width.into())), build)
    }

    pub fn at_container_named(
        self,
        name: impl Into<SharedString>,
        width: impl Into<Pixels>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        let width = f32::from(width.into());
        self.rule(When::AtContainer(Some(name.into()), width), build)
    }

    pub fn below_container_named(
        self,
        name: impl Into<SharedString>,
        width: impl Into<Pixels>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        let width = f32::from(width.into());
        self.rule(When::BelowContainer(Some(name.into()), width), build)
    }

    /// `data-open:`, `aria-expanded:`, `data-[state=active]:`, set with `.data(name, bool)`.
    pub fn when_data(
        self,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::Data(name.into()), build)
    }

    pub fn unless_data(
        self,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::NotData(name.into()), build)
    }

    /// `has-data-checked:`, an element below carries the name.
    pub fn has_data(self, name: impl Into<SharedString>, build: impl FnOnce(Self) -> Self) -> Self {
        self.rule(When::HasData(name.into()), build)
    }

    /// `in-aria-expanded:`, an element above carries the name.
    pub fn in_data(self, name: impl Into<SharedString>, build: impl FnOnce(Self) -> Self) -> Self {
        self.rule(When::InData(name.into()), build)
    }

    pub fn unless_in_data(
        self,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::NotInData(name.into()), build)
    }

    pub fn group_data(
        self,
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::GroupData(group.into(), name.into()), build)
    }

    pub fn peer_data(
        self,
        peer: impl Into<SharedString>,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        self.rule(When::PeerData(peer.into(), name.into()), build)
    }

    /// `[&>*:nth-child(n+5)]:` is `from_child(5, ..)`: that child and the next ones.
    pub fn from_child(self, number: usize, build: impl FnOnce(Self) -> Self) -> Self {
        self.children_look(|look| look.rule(When::FromChild(number), build))
    }

    /// `auto-rows-fr`: the rows share the height, the content of each keeps its own columns.
    pub fn even_rows(self) -> Self {
        self.flex()
            .flex_col()
            .children_look(|look| look.flex_1().min_h_0())
    }

    /// Whether nothing was asked of it.
    pub fn is_empty(&self) -> bool {
        let has_style = *self.style != StyleRefinement::default();
        let is_bare = self.parts.is_none() && self.rules.is_empty() && self.vars.is_empty();
        is_bare && !has_style && !self.extra.is_set()
    }

    /// `[&_td]:`, everything below that carries this tag or this data name.
    pub fn descendants(
        mut self,
        name: impl Into<SharedString>,
        build: impl FnOnce(Self) -> Self,
    ) -> Self {
        let look = build(Self::new());
        self.parts_mut().descendants.push((name.into(), look));
        self
    }

    /// Runs when the element is laid out, with the variables above it.
    pub fn using(mut self, build: impl Fn(Self, &Vars) -> Self + 'static) -> Self {
        // What it builds is only known at layout: it may have states or moves.
        self.is_live = true;
        self.push_rule(When::Always, Body::Late(std::rc::Rc::new(build)));
        self
    }
}

macro_rules! parts {
    ($($(#[$note:meta])* $name:ident: $part:ident,)*) => {
        impl Look {
            $($(#[$note])*
            pub fn $name(mut self, build: impl FnOnce(Self) -> Self) -> Self {
                let part = &mut self.parts_mut().$part;
                let before = part.take().unwrap_or_default();
                *part = Some(build(before));
                self
            })*
        }
    };
}

parts! {
    before: before,
    after: after,
    /// `*:`, the direct children.
    children_look: children,
    /// `[&_svg]:`, every icon below. It wins over the icon's own look.
    svg_look: svg,
    /// `[&_svg:not([class*='size-'])]:`. The icon's own look wins.
    svg_default: svg_default,
    placeholder: placeholder,
    selection: selection,
}

impl Look {
    /// Where the element glides from the first time it is drawn.
    pub fn starting(mut self, build: impl FnOnce(Self) -> Self) -> Self {
        let part = &mut self.parts_mut().starting;
        let before = part.take().unwrap_or_default();
        *part = Some(build(before));
        self.is_live = true;
        self
    }
}
