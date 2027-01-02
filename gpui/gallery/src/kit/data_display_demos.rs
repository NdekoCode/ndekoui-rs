use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::{Kbd, KbdGroup};

#[derive(Clone)]
struct BadgeSample {
    label: &'static str,
    variant: BadgeVariant,
}

const BADGES: [BadgeSample; 7] = [
    BadgeSample {
        label: "New",
        variant: BadgeVariant::Default,
    },
    BadgeSample {
        label: "Draft",
        variant: BadgeVariant::Secondary,
    },
    BadgeSample {
        label: "Archived",
        variant: BadgeVariant::Outline,
    },
    BadgeSample {
        label: "Paid",
        variant: BadgeVariant::Success,
    },
    BadgeSample {
        label: "Due soon",
        variant: BadgeVariant::Warning,
    },
    BadgeSample {
        label: "In review",
        variant: BadgeVariant::Info,
    },
    BadgeSample {
        label: "Overdue",
        variant: BadgeVariant::Destructive,
    },
];

#[derive(Clone)]
struct Label {
    name: &'static str,
    color: fn() -> Hsla,
}

const LABELS: [Label; 5] = [
    Label {
        name: "Design",
        color: || theme().primary,
    },
    Label {
        name: "Bug",
        color: || theme().destructive,
    },
    Label {
        name: "Ready",
        color: || theme().success,
    },
    Label {
        name: "Waiting",
        color: || theme().warning,
    },
    Label {
        name: "Docs",
        color: || theme().info,
    },
];

struct Shortcut {
    action: &'static str,
    keys: &'static [&'static str],
}

const SHORTCUTS: [Shortcut; 3] = [
    Shortcut {
        action: "Search",
        keys: &["⌘", "K"],
    },
    Shortcut {
        action: "New task",
        keys: &["C"],
    },
    Shortcut {
        action: "Send a comment",
        keys: &["⌘", "Enter"],
    },
];

pub struct BadgeDemo {
    key: Key,
}

component!(BadgeDemo);
ndekoui_gpui::default_new!(BadgeDemo);

#[allow(dead_code)]
impl BadgeDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BadgeDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .max_w_64()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_2(),
            )
            .children(BADGES.iter().map(|badge| {
                Badge::new()
                    .key(badge.label)
                    .variant(badge.variant)
                    .child(badge.label)
            }))
    }
}

pub struct ChipDemo {
    key: Key,
}

component!(ChipDemo);
ndekoui_gpui::default_new!(ChipDemo);

#[allow(dead_code)]
impl ChipDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ChipDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_2(),
            )
            .children(LABELS.iter().map(|label| {
                Chip::new()
                    .key(label.name)
                    .color((label.color)())
                    .child(label.name)
            }))
    }
}

pub struct KbdDemo {
    key: Key,
}

component!(KbdDemo);
ndekoui_gpui::default_new!(KbdDemo);

#[allow(dead_code)]
impl KbdDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for KbdDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Fr(1.0), Track::Auto])
                    .items_center()
                    .gap_x_10()
                    .gap_y_3()
                    .text_size(px(13.0)),
            )
            .children(SHORTCUTS.iter().flat_map(|shortcut| {
                Roots::new()
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(shortcut.action),
                    )
                    .child(
                        div().child(
                            KbdGroup::new().children(
                                shortcut
                                    .keys
                                    .iter()
                                    .map(|key| Kbd::new().key(*key).child(*key)),
                            ),
                        ),
                    )
            }))
    }
}
