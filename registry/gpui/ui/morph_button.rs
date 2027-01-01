use std::cell::RefCell;
use std::rc::Rc;

use gpui::ClickEvent;
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_gpui::look::Animation;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_prefers_reduced_motion, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MorphState {
    #[default]
    Idle,
    Busy,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MorphLabels {
    pub idle: String,
    pub busy: String,
    pub done: String,
}

impl MorphLabels {
    pub fn new(idle: impl Into<String>, busy: impl Into<String>, done: impl Into<String>) -> Self {
        Self {
            idle: idle.into(),
            busy: busy.into(),
            done: done.into(),
        }
    }

    pub fn of(&self, state: MorphState) -> String {
        let label = match state {
            MorphState::Idle => &self.idle,
            MorphState::Busy => &self.busy,
            MorphState::Done => &self.done,
        };
        label.clone()
    }
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SWAP
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Idle,
    Busy,
    Done,
}

fn glyphs_of(state: MorphState, has_idle_icon: bool) -> Vec<Glyph> {
    match state {
        MorphState::Busy => vec![Glyph::Busy],
        MorphState::Done => vec![Glyph::Done],
        MorphState::Idle => idle_glyphs_of(has_idle_icon),
    }
}

fn idle_glyphs_of(has_idle_icon: bool) -> Vec<Glyph> {
    if has_idle_icon {
        return vec![Glyph::Idle];
    }
    Vec::new()
}

fn glyph_key_of(glyph: &Glyph) -> &'static str {
    match glyph {
        Glyph::Idle => "idle",
        Glyph::Busy => "busy",
        Glyph::Done => "done",
    }
}

/// Taken by the glyph that draws it.
type IdleIcon = Rc<RefCell<Option<AnyElement>>>;

fn icon_of(glyph: Glyph, idle_icon: &IdleIcon) -> Option<AnyElement> {
    match glyph {
        Glyph::Busy => {
            let spin = Look::new().animate(Animation::Spin);
            let loader = LoaderCircleIcon::new().look(spin);
            Some(loader.into_any_element())
        }
        Glyph::Done => Some(CheckIcon::new().into_any_element()),
        Glyph::Idle => idle_icon.take(),
    }
}

fn busy_look_of(is_busy: bool) -> Look {
    if is_busy {
        return Look::new().disabled(|look| look.opacity(1.0));
    }
    Look::new()
}

pub struct MorphButton {
    key: Key,
    state: MorphState,
    labels: MorphLabels,
    idle_icon: Option<AnyElement>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    r#type: Option<SharedString>,
    look: Look,
    aria_label: Option<SharedString>,
    on_click: Option<Callback<ClickEvent>>,
}

component!(MorphButton);
ndekoui_gpui::default_new!(MorphButton);

impl MorphButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            state: MorphState::default(),
            labels: MorphLabels::default(),
            idle_icon: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            r#type: None,
            look: Look::new(),
            aria_label: None,
            on_click: None,
        }
    }

    pub fn state(mut self, state: MorphState) -> Self {
        self.state = state;
        self
    }

    pub fn labels(mut self, labels: MorphLabels) -> Self {
        self.labels = labels;
        self
    }

    pub fn idle_icon(mut self, idle_icon: impl IntoElement) -> Self {
        self.idle_icon = Some(idle_icon.into_any_element());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn r#type(mut self, r#type: impl Into<SharedString>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl RenderOnce for MorphButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_busy = self.state != MorphState::Idle;
        let glyph_items = glyphs_of(self.state, self.idle_icon.is_some());
        let idle_icon: IdleIcon = Rc::new(RefCell::new(self.idle_icon));
        let mode = PresenceMode::PopLayout;
        let glyphs = use_presence_list(window, cx, &glyph_items, glyph_key_of, mode);
        let glyph_rows = glyphs.rows().into_iter().map(|row| {
            let glyph = MorphGlyph {
                key: Key::here(),
                glyph: row.item,
                idle_icon: idle_icon.clone(),
                presence: row.presence,
            };
            glyph.key(row.key)
        });
        let label = self.labels.of(self.state);
        let labels_in_place = use_swap(window, cx, &label, String::clone);
        let label_rows = labels_in_place.rows().into_iter().map(|row| {
            let label = MorphLabel {
                key: Key::here(),
                label: row.item.into(),
                presence: row.presence,
            };
            label.key(SharedString::from(row.key))
        });
        let content_look = Look::new().relative().flex().items_center().gap_1p5();
        let content = AnimatedSize::new()
            .r#as(AnimatedSizeAs::Span)
            .axis(SizeAxis::Width)
            .content_look(content_look)
            .children(glyph_rows)
            .children(label_rows);
        let on_click = self.on_click;
        Button::new()
            .variant(self.variant)
            .size(self.size)
            .disabled(self.disabled || is_busy)
            .focusable_when_disabled(true)
            .look(cn([busy_look_of(is_busy), self.look]))
            .when_some(self.r#type, |button, kind| button.r#type(kind))
            .when_some(self.aria_label, |button, label| button.aria_label(label))
            .when_some(on_click, |button, on_click| {
                button.on_click(move |event| on_click.call(event))
            })
            .child(content)
    }
}

struct MorphGlyph {
    key: Key,
    glyph: Glyph,
    idle_icon: IdleIcon,
    presence: PresenceRow,
}

component!(MorphGlyph);

impl RenderOnce for MorphGlyph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = swap_motion_of(use_prefers_reduced_motion(cx));
        let presence = use_row_presence(window, cx, self.presence, motion);
        let icon = icon_of(self.glyph, &self.idle_icon);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .children(icon)
            .carried(presence)
    }
}

struct MorphLabel {
    key: Key,
    label: SharedString,
    presence: PresenceRow,
}

component!(MorphLabel);

impl RenderOnce for MorphLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = swap_motion_of(use_prefers_reduced_motion(cx));
        let presence = use_row_presence(window, cx, self.presence, motion);
        div()
            .look(presence.look())
            .child(self.label)
            .carried(presence)
    }
}
