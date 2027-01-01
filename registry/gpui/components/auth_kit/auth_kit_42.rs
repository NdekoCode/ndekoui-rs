use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{EyeIcon, LogInIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{
    RowText, enter_look, panel_foot_look, row_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{clock_of, use_countdown};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const START_MS: u64 = 1000;

const SESSION_SECONDS: u32 = 30 * 60;

const EXTENSION_SECONDS: u32 = 10 * 60;

const LONGEST_SECONDS: u32 = 60 * 60;

const NEARLY_OVER: u32 = 2 * 60;

const PERSON: &str = "Priya Sandhill";

fn shell_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .text_size(px(13.0))
}

fn banner_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_4()
        .gap_y_2()
        .px_4()
        .py_2p5()
        .transition(Moves::COLORS, 200, Curve::Default)
}

const PROJECTS: [(&str, &str); 3] = [
    ("Spring catalogue", "Edited by Priya yesterday"),
    (
        "Packaging for the tea range",
        "Edited by Priya on 18 December",
    ),
    ("Shop window, January", "Shared with 4 people"),
];

fn banner_tone_of(seconds: u32) -> Look {
    if seconds == 0 {
        return Look::new().bg(theme().foreground.opacity(0.04));
    }
    if seconds <= NEARLY_OVER {
        return Look::new().bg(theme().destructive.opacity(0.1));
    }
    Look::new().bg(theme().warning.opacity(0.15))
}

fn extended(seconds: u32) -> u32 {
    let longer = seconds + EXTENSION_SECONDS;
    longer.min(LONGEST_SECONDS)
}

fn announcement_of(seconds: u32) -> &'static str {
    match seconds {
        0 => "The session has ended",
        NEARLY_OVER => "Two minutes left",
        _ => "",
    }
}

fn morph_of(is_starting: bool) -> MorphState {
    if is_starting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn start_labels() -> MorphLabels {
    MorphLabels::new("View as Priya", "Opening", "Open")
}

struct PageAsPerson {
    key: Key,
}

component!(PageAsPerson);

impl PageAsPerson {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PageAsPerson {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_4()
                    .sm(|look| look.p_6()),
                enter_look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(Avatar::new().look(Look::new().size_7()).seed(PERSON))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("Projects of {PERSON}")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col()
                            .rounded(theme().radius_xl),
                    )
                    .role(Role::List)
                    .children(PROJECTS.into_iter().map(|(title, line)| {
                        div()
                            .id(title)
                            .look(row_look())
                            .child(RowText::new().title(title).line(line))
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Read only"),
                            )
                    })),
            )
    }
}

pub struct AuthKit42 {
    key: Key,
}

component!(AuthKit42);
ndekoui_gpui::default_new!(AuthKit42);

#[allow(dead_code)]
impl AuthKit42 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit42 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seconds = use_countdown(window, cx);
        use_hook(window, cx, {
            let seconds = seconds.clone();
            move || seconds.set(SESSION_SECONDS)
        });
        let is_starting = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let left = seconds();
        let is_viewing = left > 0;
        let is_longest = left > LONGEST_SECONDS - EXTENSION_SECONDS;
        let start = {
            let is_starting = is_starting.clone();
            let seconds = seconds.clone();
            move |_: ClickEvent| {
                is_starting.set(true);
                let finish = {
                    let is_starting = is_starting.clone();
                    let seconds = seconds.clone();
                    move || {
                        is_starting.set(false);
                        seconds.set(SESSION_SECONDS);
                    }
                };
                timeouts.schedule(finish, START_MS);
            }
        };
        let extend = {
            let seconds = seconds.clone();
            move |_: ClickEvent| {
                let current = *seconds.peek();
                seconds.set(extended(current));
            }
        };

        div()
            .look(shell_look())
            .role(Role::Region)
            .aria_label("Viewing as another member")
            .child(LiveRegion::new().message(announcement_of(left)))
            .child(
                div()
                    .look(cn([banner_look(), banner_tone_of(left)]))
                    .map(|parent| {
                        if is_viewing {
                            return parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_basis(rems(14.0))
                                                .items_center()
                                                .gap_2(),
                                        )
                                        .child(
                                            EyeIcon::new().look(Look::new().size_4().flex_shrink_0()),
                                        )
                                        .child(
                                            html::inline()
                                                .look(Look::new().min_w_0())
                                                .child("You see Halden as ")
                                                .child(
                                                    div()
                                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                        .child(PERSON),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_1p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().mr_1().font_weight(FontWeight::MEDIUM).tabular(),
                                                )
                                                .role(Role::Timer)
                                                .child(format!("{} left", clock_of(left))),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .disabled(is_longest)
                                                .on_click(extend)
                                                .child(PlusIcon::new().look(Look::new().size_3p5()))
                                                .child("10 minutes"),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().rounded(theme().radius_md))
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| seconds.set(0))
                                                .child("Stop"),
                                        ),
                                );
                        }
                        parent
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("You are back in your own account"),
                            )
                    }),
            )
            .map(|parent| {
                if is_viewing {
                    return parent.child(PageAsPerson::new());
                }
                parent
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap_4()
                                        .p_4()
                                        .sm(|look| look.p_6()),
                                    enter_look(),
                                ]),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        Avatar::new().look(Look::new().size_10()).seed(PERSON),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(PERSON),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Member, asked for help with a missing project"),
                                            ),
                                    ),
                            )
                            .child(
                                MorphButton::new()
                                    .state(morph_of(is_starting()))
                                    .labels(start_labels())
                                    .idle_icon(move || LogInIcon::new().into_any_element())
                                    .on_click(start),
                            ),
                    )
            })
            .child(
                div()
                    .look(panel_foot_look())
                    .child(
                        "Viewing lasts 30 minutes, changes nothing and is written to the audit log. Priya gets an email.",
                    ),
            )
    }
}
