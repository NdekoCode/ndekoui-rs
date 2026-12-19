use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{Perk, PerkId, share_of};
use super::perk_marks::PerkMark;

const FILL: &str = "block h-full rounded-full bg-(--tint)";

fn eased_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-transform duration-700 ease-(--ease-out-strong)"
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClaimPhase {
    Open,
    Claimed,
    Full,
}

fn phase_of(has_claimed: bool, is_full: bool) -> ClaimPhase {
    if has_claimed {
        return ClaimPhase::Claimed;
    }
    if is_full {
        return ClaimPhase::Full;
    }
    ClaimPhase::Open
}

fn phase_key_of(phase: ClaimPhase) -> &'static str {
    match phase {
        ClaimPhase::Open => "open",
        ClaimPhase::Claimed => "claimed",
        ClaimPhase::Full => "full",
    }
}

/// The bar's fill, slid left by the share still open.
fn fill_style_of(claimed: u32, cap: u32) -> String {
    let share = share_of(claimed, cap);
    let open = 1.0 - share;
    let remaining = open * 100.0;
    let remaining_text = number_text(remaining);
    format!("transform:translateX(-{remaining_text}%)")
}

/// What the card offers for its phase: the claim button, the claimed
/// mark, or a button that says the spots are gone.
fn phase_view_of(
    phase: ClaimPhase,
    perk_id: PerkId,
    is_pressed: bool,
    on_claim: EventHandler<PerkId>,
) -> Element {
    match phase {
        ClaimPhase::Open => rsx! {
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                onclick: move |_| on_claim.call(perk_id),
                class: pressed_quiet_of(is_pressed),
                "Claim this perk"
            }
        },
        ClaimPhase::Claimed => rsx! {
            span { class: "text-success-foreground flex h-8 items-center gap-1.5 text-[13px] font-medium",
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                }
                "Claimed"
            }
        },
        ClaimPhase::Full => rsx! {
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                disabled: true,
                "All spots claimed"
            }
        },
    }
}

/// One perk: its mark, what it gives, how many spots are claimed out of
/// its cap with a bar that fills, and the claim button that turns into a
/// claimed mark or a full notice.
#[component]
pub fn PerkCard(
    perk: Perk,
    claimed: u32,
    has_claimed: bool,
    is_pressed: bool,
    on_claim: EventHandler<PerkId>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let eased = eased_of(should_reduce_motion());
    let fill_class = cn(&[FILL, eased]);
    let is_full = claimed >= perk.cap;
    let left = perk.cap.saturating_sub(claimed);
    let phase = phase_of(has_claimed, is_full);
    let fill_style = fill_style_of(claimed, perk.cap);
    let color = series_color_of(perk.series);
    let tint = format!("--tint:{color};--gem:{color}");
    let swap_key = phase_key_of(phase);
    let action = phase_view_of(phase, perk.id, is_pressed, on_claim);
    rsx! {
        article {
            style: tint,
            class: "hairline-ring ring-border flex flex-col gap-5 rounded-xl bg-[color-mix(in_oklab,var(--tint)_7%,var(--card))] p-5 @2xl:p-6",
            header { class: "flex items-center gap-3",
                span { class: "gem-plate inline-flex size-9 shrink-0 items-center justify-center rounded-lg",
                    PerkMark { perk: perk.id, class: "size-5" }
                }
                h3 { class: "text-sm font-medium", "{perk.title}" }
            }
            p { class: "text-muted-foreground text-[13px] leading-relaxed text-pretty",
                "{perk.detail}"
            }
            div { class: "mt-auto flex flex-col gap-3",
                div { class: "flex flex-col gap-2",
                    p { class: "flex items-baseline gap-1.5",
                        MotionNumber {
                            value: f64::from(claimed),
                            class: "text-3xl font-semibold",
                        }
                        span { class: "text-muted-foreground text-[13px] tabular-nums",
                            "of {perk.cap} claimed"
                        }
                    }
                    div {
                        role: "meter",
                        aria_label: "{perk.title}: spots claimed",
                        aria_valuemin: "0",
                        aria_valuemax: "{perk.cap}",
                        aria_valuenow: "{claimed}",
                        class: "bg-foreground/10 h-2 overflow-hidden rounded-full",
                        span { style: fill_style, class: fill_class }
                    }
                    p { class: "text-muted-foreground flex items-baseline gap-1 text-xs",
                        MotionNumber { value: f64::from(left) }
                        "left"
                    }
                }
                Swap { swap_key, class: "self-start", {action} }
            }
        }
    }
}
