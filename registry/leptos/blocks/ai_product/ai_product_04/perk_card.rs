use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::use_prefers_reduced_motion;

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
    is_pressed: Signal<bool>,
    on_claim: Callback<PerkId>,
) -> AnyView {
    match phase {
        ClaimPhase::Open => {
            let class = Signal::derive(move || {
                let pressed = is_pressed.get();
                let classes = pressed_quiet_of(pressed);
                classes.to_string()
            });
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    on_click=move |_| on_claim.run(perk_id)
                    class=class
                >
                    "Claim this perk"
                </Button>
            }
            .into_any()
        }
        ClaimPhase::Claimed => view! {
            <span class="text-success-foreground flex h-8 items-center gap-1.5 text-[13px] font-medium">
                <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                "Claimed"
            </span>
        }
        .into_any(),
        ClaimPhase::Full => view! {
            <Button r#type="button" variant=ButtonVariant::Outline disabled=true>
                "All spots claimed"
            </Button>
        }
        .into_any(),
    }
}

/// One perk: its mark, what it gives, how many spots are claimed out of
/// its cap with a bar that fills, and the claim button that turns into a
/// claimed mark or a full notice.
#[component]
pub fn PerkCard(
    perk: Perk,
    #[prop(into)] claimed: Signal<u32>,
    #[prop(into)] has_claimed: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<PerkId>>,
    on_claim: Callback<PerkId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let fill_class = move || {
        let eased = eased_of(should_reduce_motion.get());
        cn(&[FILL, eased])
    };
    let is_full = Signal::derive(move || claimed.get() >= perk.cap);
    let phase = Memo::new(move |_| {
        let has_claimed_now = has_claimed.get();
        let is_full_now = is_full.get();
        phase_of(has_claimed_now, is_full_now)
    });
    let count = Signal::derive(move || {
        let current = claimed.get();
        f64::from(current)
    });
    let left = Signal::derive(move || {
        let current = claimed.get();
        let left = perk.cap.saturating_sub(current);
        f64::from(left)
    });
    let fill_style = move || fill_style_of(claimed.get(), perk.cap);
    let color = series_color_of(perk.series);
    let tint = format!("--tint:{color};--gem:{color}");
    let is_pressed = Signal::derive(move || pressed.get() == Some(perk.id));
    let swap_key = Signal::derive(move || {
        let current = phase.get();
        let key = phase_key_of(current);
        key.to_string()
    });
    let meter_label = format!("{}: spots claimed", perk.title);
    let cap_text = perk.cap.to_string();
    let value_now = move || claimed.get().to_string();
    let perk_id = perk.id;
    let action = move || phase_view_of(phase.get(), perk_id, is_pressed, on_claim);
    view! {
        <article
            style=tint
            class="hairline-ring ring-border flex flex-col gap-5 rounded-xl bg-[color-mix(in_oklab,var(--tint)_7%,var(--card))] p-5 @2xl:p-6"
        >
            <header class="flex items-center gap-3">
                <span class="gem-plate inline-flex size-9 shrink-0 items-center justify-center rounded-lg">
                    <PerkMark perk=perk.id class="size-5" />
                </span>
                <h3 class="text-sm font-medium">{perk.title}</h3>
            </header>
            <p class="text-muted-foreground text-[13px] leading-relaxed text-pretty">
                {perk.detail}
            </p>
            <div class="mt-auto flex flex-col gap-3">
                <div class="flex flex-col gap-2">
                    <p class="flex items-baseline gap-1.5">
                        <MotionNumber value=count class="text-3xl font-semibold" />
                        <span class="text-muted-foreground text-[13px] tabular-nums">
                            "of "
                            {perk.cap}
                            " claimed"
                        </span>
                    </p>
                    <div
                        role="meter"
                        aria-label=meter_label
                        aria-valuemin="0"
                        aria-valuemax=cap_text
                        aria-valuenow=value_now
                        class="bg-foreground/10 h-2 overflow-hidden rounded-full"
                    >
                        <span style=fill_style class=fill_class></span>
                    </div>
                    <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                        <MotionNumber value=left />
                        "left"
                    </p>
                </div>
                <Swap swap_key=swap_key class="self-start">
                    {action}
                </Swap>
            </div>
        </article>
    }
}
