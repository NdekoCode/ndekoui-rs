use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;

use super::data::{Channel, NotificationValues, SwitchKey};
use super::settings_kit::{SwitchRow, settings_surface_base_look};

fn fold_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

impl PartialEq for Channel {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

struct LineRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LineRow);

impl LineRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for LineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}

pub struct SwappingLine {
    key: Key,
    text: String,
}

component!(SwappingLine);
ndekoui_gpui::default_new!(SwappingLine);

#[allow(dead_code)]
impl SwappingLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwappingLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = line_variants_of(should_reduce_motion());
        let lines = use_swap(window, cx, &text, String::clone);
        let rows = lines.rows();
        div()
            .look(Look::new().relative().block())
            .children(rows.into_iter().map(|row| {
                LineRow::new(row.presence, motion)
                    .key(row.key.to_string())
                    .text(row.item.to_string())
            }))
    }
}

pub struct Fold {
    key: Key,
    is_open: bool,
    children: Vec<AnyElement>,
}

component!(Fold);
ndekoui_gpui::default_new!(Fold);

#[allow(dead_code)]
impl Fold {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_open: false,
            children: Vec::new(),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl ParentElement for Fold {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Fold {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_open, children, ..
        } = self;

        AnimatedSize::new()
            .look(Look::new().m_0())
            .content_look(Look::new().p_0())
            .when(is_open, |parent| {
                parent.child(div().look(fold_look()).children(children))
            })
    }
}

fn master_line_of(channel: &'static Channel, is_on: bool) -> &'static str {
    if is_on {
        return channel.master_line;
    }
    channel.off_line
}

pub struct ChannelEvents {
    key: Key,
    channel: &'static Channel,
    values: NotificationValues,
    on_switch: EventHandler<(SwitchKey, bool)>,
}

component!(ChannelEvents);

#[allow(dead_code)]
impl ChannelEvents {
    #[track_caller]
    pub fn new(channel: &'static Channel, values: NotificationValues) -> Self {
        Self {
            key: Key::here(),
            channel,
            values,
            on_switch: Callback::new(|_| {}),
        }
    }

    pub fn on_switch(mut self, on_switch: impl Fn((SwitchKey, bool)) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }
}

impl RenderOnce for ChannelEvents {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            channel,
            values,
            on_switch,
            ..
        } = self;

        let master_key = channel.master_key;
        let is_on = values.is_on(master_key);
        let master_line = master_line_of(channel, is_on);
        let switch_master = {
            let on_switch = on_switch.clone();
            move |checked: bool| on_switch.call((master_key, checked))
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(channel.events_title),
            )
            .child(
                div()
                    .look(settings_surface_base_look())
                    .child(
                        SwitchRow::new()
                            .label(channel.master_label)
                            .line(SwappingLine::new().text(master_line).into_any_element())
                            .checked(is_on)
                            .on_checked_change(switch_master),
                    )
                    .child(
                        Fold::new()
                            .is_open(is_on)
                            .children(channel.events.iter().map(|event| {
                                SwitchRow::new()
                                    .key(event.key)
                                    .label(event.label)
                                    .line(event.line.into_any_element())
                                    .checked(values.is_on(event.key))
                                    .on_checked_change({
                                        let on_switch = on_switch.clone();
                                        move |checked: bool| {
                                            on_switch.call((event.key, checked));
                                        }
                                    })
                            })),
                    ),
            )
    }
}
