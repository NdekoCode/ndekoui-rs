use gpui::ClickEvent;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, LogOutIcon, ReceiptIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::components::ui::progress::{Progress, ProgressLabel};
use crate::components::user_menu::parts::face::{
    Face, FaceStage, face_chevron_look, face_trigger_look, notice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    Starter,
    Team,
}

impl Plan {
    fn label(self) -> &'static str {
        match self {
            Self::Starter => "Starter plan",
            Self::Team => "Team plan",
        }
    }

    fn meters(self) -> [Meter; 2] {
        match self {
            Self::Starter => [
                Meter {
                    label: "Parcels",
                    used: 92,
                    limit: 100,
                },
                Meter {
                    label: "Seats",
                    used: 2,
                    limit: 3,
                },
            ],
            Self::Team => [
                Meter {
                    label: "Parcels",
                    used: 92,
                    limit: 1000,
                },
                Meter {
                    label: "Seats",
                    used: 2,
                    limit: 20,
                },
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Meter {
    label: &'static str,
    used: u32,
    limit: u32,
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.text_color(theme().muted_foreground).size_4())
}

fn advice_of(plan: Plan) -> &'static str {
    match plan {
        Plan::Starter => "8 parcels left this month. Illustrative numbers.",
        Plan::Team => "Plenty of room this month. Illustrative numbers.",
    }
}

struct MeterRow {
    key: Key,
    meter: Meter,
}

component!(MeterRow);

impl MeterRow {
    #[track_caller]
    pub fn new(meter: Meter) -> Self {
        Self {
            key: Key::here(),
            meter,
        }
    }
}

impl RenderOnce for MeterRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { meter, .. } = self;

        Progress::new()
            .value(f64::from(meter.used))
            .max(f64::from(meter.limit))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        ProgressLabel::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .child(meter.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{} of {}", meter.used, meter.limit)),
                    ),
            )
    }
}

pub struct UserMenu07 {
    key: Key,
}

component!(UserMenu07);
ndekoui_gpui::default_new!(UserMenu07);

#[allow(dead_code)]
impl UserMenu07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plan = use_signal(window, cx, || Plan::Starter);
        let is_starter = plan() == Plan::Starter;
        let upgrade = {
            let plan = plan.clone();
            move |_: ClickEvent| {
                plan.set(Plan::Team);
                toast::success("You are now on the Team plan", ToastOptions::new());
            }
        };
        FaceStage::new().child(
            Popover::new()
                .child(
                    PopoverTrigger::new()
                        .look(face_trigger_look())
                        .child(Face::new().name("Tove Amsel").hint(plan().label()))
                        .child(ChevronsUpDownIcon::new().look(face_chevron_look())),
                )
                .child(
                    PopoverContent::new()
                        .look(Look::new().flex().w(rems(17.0)).flex_col().gap_1().p_1p5())
                        .align(Align::Start)
                        .child(
                            div()
                                .look(card_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_2(),
                                        )
                                        .child(
                                            PopoverTitle::new()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Usage"),
                                        )
                                        .child(
                                            Badge::new()
                                                .variant(BadgeVariant::Secondary)
                                                .child(plan().label()),
                                        ),
                                )
                                .children(
                                    plan()
                                        .meters()
                                        .into_iter()
                                        .map(|meter| MeterRow::new(meter).key(meter.label)),
                                )
                                .child(
                                    PopoverDescription::new()
                                        .look(Look::new().text_xs().line_height(rems(1.0)))
                                        .child(advice_of(plan())),
                                )
                                .map(|parent| {
                                    if is_starter {
                                        return parent.child(
                                            Button::new()
                                                .look(Look::new().w_full())
                                                .on_click(upgrade)
                                                .child("Upgrade to Team"),
                                        );
                                    }
                                    parent.child(
                                        Button::new()
                                            .look(Look::new().w_full())
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| plan.set(Plan::Starter))
                                            .child("Go back to Starter"),
                                    )
                                }),
                        )
                        .child(
                            html::button()
                                .look(row_look())
                                .on_click(notice("Your invoices would open here"))
                                .child(ReceiptIcon::new())
                                .child("Invoices"),
                        )
                        .child(
                            html::button()
                                .look(row_look())
                                .on_click(notice("You would be signed out here"))
                                .child(LogOutIcon::new())
                                .child("Sign out"),
                        ),
                ),
        )
    }
}
