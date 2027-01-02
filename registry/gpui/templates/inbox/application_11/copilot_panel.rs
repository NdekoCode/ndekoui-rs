use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::{CallStatus, series_color_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::copilot_steps::CopilotSteps;
use super::customer_card::CustomerCard;
use super::data::{CUSTOMER_FIELDS, MODEL, StepId, Ticket, WRITER};
use super::refund_request::RefundRequest;
use super::session::{Decision, RefundStatus, StepRun};

const WORKING_WORDS: [&str; 4] = [
    "Reading the ticket",
    "Looking up the customer",
    "Searching the help center",
    "Drafting a reply",
];

const RESTING_WORDS: [&str; 4] = ["Nothing to suggest", "Waiting on you", "Starting", "Done"];

#[derive(Clone, Debug, PartialEq)]
pub struct CopilotWork {
    pub steps: Vec<StepRun>,
    pub looked_up_fields: usize,
    pub articles_found: usize,
    pub refund: RefundStatus,
}

fn working_word_of(id: StepId) -> &'static str {
    match id {
        StepId::Read => WORKING_WORDS[0],
        StepId::Lookup => WORKING_WORDS[1],
        StepId::Search => WORKING_WORDS[2],
        StepId::Draft => WORKING_WORDS[3],
    }
}

fn status_words() -> Vec<String> {
    let words = WORKING_WORDS.iter().chain(RESTING_WORDS.iter());
    words.map(|word| word.to_string()).collect()
}

fn status_of(work: Option<&CopilotWork>) -> &'static str {
    let Some(work) = work else {
        return "Nothing to suggest";
    };
    if work.refund == RefundStatus::Asking {
        return "Waiting on you";
    }
    let running = work
        .steps
        .iter()
        .find(|run| run.status == CallStatus::Running);
    if let Some(running) = running {
        return working_word_of(running.id);
    }
    if work.steps.is_empty() {
        return "Starting";
    }
    "Done"
}

fn looked_up_of(work: Option<&CopilotWork>) -> usize {
    let Some(work) = work else {
        return CUSTOMER_FIELDS.len();
    };
    work.looked_up_fields
}

fn request_of(work: Option<&CopilotWork>, shows_refund: bool) -> Option<RefundStatus> {
    let work = work?;
    if !shows_refund {
        return None;
    }
    if work.refund == RefundStatus::None {
        return None;
    }
    Some(work.refund)
}

pub struct CopilotPanel {
    key: Key,
    ticket: Option<&'static Ticket>,
    work: Option<CopilotWork>,
    shows_refund: bool,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
    look: Look,
}

component!(CopilotPanel);
ndekoui_gpui::default_new!(CopilotPanel);

#[allow(dead_code)]
impl CopilotPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            ticket: None,
            work: None,
            shows_refund: false,
            pressed: None,
            on_decide: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn ticket(mut self, ticket: Option<&'static Ticket>) -> Self {
        self.ticket = ticket;
        self
    }

    pub fn work(mut self, work: Option<CopilotWork>) -> Self {
        self.work = work;
        self
    }

    pub fn shows_refund(mut self, shows_refund: bool) -> Self {
        self.shows_refund = shows_refund;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CopilotPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            ticket,
            work,
            shows_refund,
            pressed,
            on_decide,
            look,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let status = status_of(work.as_ref());
        let request = request_of(work.as_ref(), shows_refund);
        let looked_up = looked_up_of(work.as_ref());
        let has_ticket = ticket.is_some();
        let has_work = work.is_some();
        let shows_nothing_to_suggest = has_ticket && !has_work;
        let panel_look = cn([Look::new().flex().min_h_0().flex_col().gap_3(), look]);

        div()
            .look(panel_look)
            .child(
                div()
                    .look(
                        Look::new().flex().flex_shrink_0().items_start().gap_2p5().px_1(),
                    )
                    .child(
                        MeshTile::new()
                            .seed(WRITER.name)
                            .color(series_color_of(WRITER.series))
                            .size(MeshTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Copilot"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(BrandTile::new().brand(MODEL.brand))
                                            .child(MODEL.name),
                                    ),
                            )
                            .when(
                                has_ticket,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(WordRoll::new().text(status).labels(status_words())),
                                        )
                                },
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_1()
                            .pb_1(),
                    )
                    .track_scroll(&follow.handle())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .when(
                                !has_ticket,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .px_1()
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.625)),
                                                )
                                                .child(
                                                    "Open a ticket and the copilot gets to work: it reads the message, looks up the customer and searches the help center.",
                                                ),
                                        )
                                },
                            )
                            .when_some(
                                ticket,
                                |parent, ticket| {
                                    parent
                                        .child(
                                            CustomerCard::new(&ticket.customer)
                                                .looked_up_fields(looked_up),
                                        )
                                },
                            )
                            .when_some(
                                work,
                                |parent, work| {
                                    parent
                                        .child(
                                            div()
                                                .look(Look::new().px_2())
                                                .child(
                                                    CopilotSteps::new(work.steps.clone())
                                                        .articles_found(work.articles_found),
                                                ),
                                        )
                                },
                            )
                            .when(
                                shows_nothing_to_suggest,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .px_1()
                                                        .text_xs()
                                                        .line_height(rems(1.25)),
                                                )
                                                .child(
                                                    "Nothing to suggest here. This demonstration follows one ticket, the torn bag.",
                                                ),
                                        )
                                },
                            )
                            .when_some(
                                request,
                                |parent, request| {
                                    parent
                                        .child(
                                            RefundRequest::new(request)
                                                .pressed(pressed)
                                                .on_decide(move |event| on_decide.call(event)),
                                        )
                                },
                            )
                            .when(
                                has_ticket,
                                |parent| {
                                    parent
                                        .child(
                                            Badge::new()
                                                .look(Look::new().mx_1())
                                                .variant(BadgeVariant::Secondary)
                                                .child("Illustrative figures"),
                                        )
                                },
                            ),
                    )
                    .child(follow.probe()),
            )
    }
}
