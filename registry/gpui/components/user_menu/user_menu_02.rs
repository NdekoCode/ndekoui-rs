use ndekoui_gpui::icons::{ChevronsUpDownIcon, TimerIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look,
};

#[derive(Clone)]
struct Status {
    id: &'static str,
    label: &'static str,
    dot: fn() -> Look,
}

static STATUSES: [Status; 4] = [
    Status {
        id: "available",
        label: "Available",
        dot: || Look::new().bg(theme().success),
    },
    Status {
        id: "meeting",
        label: "In a meeting",
        dot: || Look::new().bg(theme().warning),
    },
    Status {
        id: "focus",
        label: "Focusing",
        dot: || Look::new().bg(theme().info),
    },
    Status {
        id: "away",
        label: "Away",
        dot: || Look::new().bg(theme().muted_foreground.opacity(0.6)),
    },
];

#[derive(Clone)]
struct Expiry {
    id: &'static str,
    label: &'static str,
    until: &'static str,
}

static EXPIRIES: [Expiry; 4] = [
    Expiry {
        id: "half-hour",
        label: "In 30 minutes",
        until: "for 30 minutes",
    },
    Expiry {
        id: "hour",
        label: "In 1 hour",
        until: "for 1 hour",
    },
    Expiry {
        id: "today",
        label: "At the end of the day",
        until: "until tonight",
    },
    Expiry {
        id: "never",
        label: "Never",
        until: "",
    },
];

fn dot_look() -> Look {
    Look::new().size_2().flex_shrink_0().rounded_full()
}

fn face_dot_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .size_2p5()
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn status_of(id: &str) -> &'static Status {
    let found = STATUSES.iter().find(|status| status.id == id);
    found.unwrap_or(&STATUSES[0])
}

fn expiry_of(id: &str) -> &'static Expiry {
    let found = EXPIRIES.iter().find(|expiry| expiry.id == id);
    found.unwrap_or(&EXPIRIES[3])
}

fn hint_of(status_id: &str, expiry_id: &str) -> String {
    let status = status_of(status_id);
    let expiry = expiry_of(expiry_id);
    let has_end = !expiry.until.is_empty();
    let is_default = status.id == STATUSES[0].id;
    let shows_end = has_end && !is_default;
    if !shows_end {
        return status.label.to_string();
    }
    format!("{} {}", status.label, expiry.until)
}

pub struct UserMenu02 {
    key: Key,
}

component!(UserMenu02);
ndekoui_gpui::default_new!(UserMenu02);

#[allow(dead_code)]
impl UserMenu02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || "meeting".to_string());
        let expiry = use_signal(window, cx, || "hour".to_string());
        let hint = hint_of(&status(), &expiry());
        let is_default = status() == STATUSES[0].id;
        let face_dot = cn([face_dot_look(), (status_of(&status()).dot)()]);
        FaceStage::new()
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(face_trigger_look())
                            .child(
                                Face::new()
                                    .name("Ilan Brook")
                                    .hint(hint.clone())
                                    .child(div().look(face_dot)),
                            )
                            .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(15.25)))
                            .child(DropdownMenuLabel::new().child("Status"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(status())
                                    .on_value_change({
                                        let status = status.clone();
                                        move |next: String| status.set(next)
                                    })
                                    .children(STATUSES.iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.id)
                                            .value(option.id)
                                            .child(div().look(cn([dot_look(), (option.dot)()])))
                                            .child(option.label)
                                    })),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuSub::new()
                                    .child(
                                        DropdownMenuSubTrigger::new()
                                            .disabled(is_default)
                                            .child(TimerIcon::new())
                                            .child("Clear it"),
                                    )
                                    .child(
                                        DropdownMenuSubContent::new()
                                            .look(Look::new().w_48())
                                            .child(
                                                DropdownMenuRadioGroup::new()
                                                    .value(expiry())
                                                    .on_value_change(move |next: String| {
                                                        expiry.set(next)
                                                    })
                                                    .children(EXPIRIES.iter().map(|option| {
                                                        DropdownMenuRadioItem::new()
                                                            .key(option.id)
                                                            .value(option.id)
                                                            .child(option.label)
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .disabled(is_default)
                                    .on_click(move |_| status.set(STATUSES[0].id.to_string()))
                                    .child(XIcon::new())
                                    .child("Clear now"),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(hint))
    }
}
