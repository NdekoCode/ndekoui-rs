use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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

/// The words the status rolls through while the copilot works, in the
/// order of its steps.
const WORKING_WORDS: [&str; 4] = [
    "Reading the ticket",
    "Looking up the customer",
    "Searching the help center",
    "Drafting a reply",
];

const RESTING_WORDS: [&str; 4] = ["Nothing to suggest", "Waiting on you", "Starting", "Done"];

/// What the copilot did on the ticket it follows.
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

/// The request only shows where the panel is asked to show it, and only
/// once the copilot has asked.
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

/// The copilot follows one ticket: `work` is none on any other, where the
/// panel shows the customer and nothing to suggest. On a phone the refund
/// request sits above the reply box, so `shows_refund` is false.
#[component]
pub fn CopilotPanel(
    #[props(!optional)] ticket: Option<&'static Ticket>,
    #[props(!optional)] work: Option<CopilotWork>,
    shows_refund: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
    #[props(default)] class: &'static str,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let status = status_of(work.as_ref());
    let request = request_of(work.as_ref(), shows_refund);
    let looked_up = looked_up_of(work.as_ref());
    let has_ticket = ticket.is_some();
    let has_work = work.is_some();
    let shows_nothing_to_suggest = has_ticket && !has_work;
    let panel_class = cn(&["flex min-h-0 flex-col gap-3", class]);

    rsx! {
        div { class: panel_class,
            header { class: "flex shrink-0 items-start gap-2.5 px-1",
                MeshTile {
                    seed: WRITER.name,
                    color: series_color_of(WRITER.series),
                    size: MeshTileSize::Lg,
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    div { class: "flex items-center gap-2",
                        h2 { class: "min-w-0 flex-1 truncate text-sm font-medium",
                            "Copilot"
                        }
                        span { class: "text-muted-foreground flex shrink-0 items-center gap-1.5 text-xs",
                            BrandTile { brand: MODEL.brand }
                            "{MODEL.name}"
                        }
                    }
                    if has_ticket {
                        span { class: "text-muted-foreground text-xs",
                            WordRoll { text: status, labels: status_words() }
                        }
                    }
                }
            }

            // The scroller exists before a ticket is open, so it is there to
            // follow once cards arrive.
            div {
                onmounted: move |event| follow.on_mounted(event),
                onscroll: move |event| follow.update_pinned(event),
                class: "-mx-1 min-h-0 flex-1 overflow-y-auto px-1 pb-1",
                div {
                    class: "flex flex-col gap-3",
                    onresize: move |_| follow.follow(),
                    if !has_ticket {
                        p { class: "text-muted-foreground px-1 text-[13px] leading-relaxed",
                            "Open a ticket and the copilot gets to work: it reads the message, looks up the customer and searches the help center."
                        }
                    }
                    if let Some(ticket) = ticket {
                        CustomerCard {
                            customer: &ticket.customer,
                            looked_up_fields: looked_up,
                        }
                    }
                    if let Some(work) = work {
                        div { class: "px-2",
                            CopilotSteps {
                                steps: work.steps.clone(),
                                articles_found: work.articles_found,
                            }
                        }
                    }
                    if shows_nothing_to_suggest {
                        p { class: "text-muted-foreground px-1 text-xs leading-5",
                            "Nothing to suggest here. This demonstration follows one ticket, the torn bag."
                        }
                    }
                    if let Some(request) = request {
                        RefundRequest { status: request, pressed, on_decide }
                    }
                    if has_ticket {
                        Badge { variant: BadgeVariant::Secondary, class: "mx-1", "Illustrative figures" }
                    }
                }
            }
        }
    }
}
