use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::wash::Wash;

use super::data::{PLANS, Plan, PlanId, RENEWAL_DATE, RENEWAL_DAY};
use super::session::{BillingState, is_too_small, plan_of};
use super::settings_frame::SURFACE;

const WHOLE_DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const PLAN_RADIO: &str = "focus-visible:ring-ring/25 relative flex w-full cursor-pointer items-center gap-3 rounded-md px-3 py-2.5 text-start outline-none focus-visible:ring-[3px] data-disabled:cursor-not-allowed data-disabled:opacity-50";

const THUMB: &str = "bg-primary/[0.07] hairline-ring ring-primary/30 absolute inset-0 rounded-md";

#[derive(Clone, PartialEq)]
struct PlanStatus {
    key: &'static str,
    label: String,
    variant: BadgeVariant,
}

fn status_of(is_cancelling: bool) -> PlanStatus {
    if is_cancelling {
        return PlanStatus {
            key: "cancelling",
            label: format!("Cancels on {RENEWAL_DAY}"),
            variant: BadgeVariant::Warning,
        };
    }
    PlanStatus {
        key: "active",
        label: "Active".to_string(),
        variant: BadgeVariant::Success,
    }
}

fn renewal_line_of(is_cancelling: bool, plan: Plan) -> String {
    let is_free = plan.price == 0;
    if is_free {
        return format!("{} seats, free, nothing to renew", plan.seats);
    }
    if is_cancelling {
        return format!("Ends on {RENEWAL_DATE}, then moves to Starter. Nothing more is charged");
    }
    format!("{} seats · Renews on {RENEWAL_DATE}", plan.seats)
}

fn whole_dollars_of(amount: u32) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &WHOLE_DOLLARS);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(f64::from(amount))
}

fn price_line_of(plan: Plan) -> String {
    if plan.price == 0 {
        return "Free".to_string();
    }
    let price = whole_dollars_of(plan.price);
    format!("{price} a month")
}

fn switch_labels_of(picked: Plan) -> MorphLabels {
    let idle = format!("Switch to {}", picked.name);
    MorphLabels::new(idle, "Switching", "Switched")
}

fn switch_state_of(is_switching: bool) -> MorphState {
    if is_switching {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn plan_line_of(plan: Plan, is_blocked: bool, seats_used: f64) -> String {
    if is_blocked {
        return format!("{seats_used} seats in use");
    }
    format!("{} seats. {}", plan.seats, plan.line)
}

fn end_label_of(is_cancelling: bool) -> &'static str {
    if is_cancelling {
        return "Resume subscription";
    }
    "Cancel subscription"
}

/// Only Cancel opens something: Resume acts at once.
fn end_expanded_of(is_cancelling: bool, is_confirming: bool) -> Option<String> {
    if is_cancelling {
        return None;
    }
    Some(is_confirming.to_string())
}

/// Cancelling is quiet until it is pending; Resume is then the action the card asks for.
fn end_look_of(is_cancelling: bool, pressed: Option<&'static str>) -> String {
    if is_cancelling {
        let is_resume_pressed = pressed == Some("resume");
        return cn(&["text-primary-ink", pressed_quiet_of(is_resume_pressed)]);
    }
    let is_cancel_pressed = pressed == Some("cancel");
    cn(&["text-destructive-ink", pressed_quiet_of(is_cancel_pressed)])
}

/// The one highlight of the chooser: it travels to the plan picked.
#[component]
fn Thumb(group: TravelGroup, transition: Transition) -> Element {
    let thumb = use_travel(group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: THUMB,
            "data-ndekoui-travel": thumb.mark(),
            onmounted: move |event| thumb.on_mounted(event),
        }
    }
}

#[component]
fn PlanRadio(
    plan: Plan,
    picked_id: PlanId,
    current_id: PlanId,
    seats_used: f64,
    thumb: TravelGroup,
    travel: Transition,
) -> Element {
    let id = plan.id;
    let is_blocked = is_too_small(id, seats_used);
    let is_picked = picked_id == id;
    let is_current = current_id == id;
    let line = plan_line_of(plan, is_blocked, seats_used);
    let price_line = price_line_of(plan);
    rsx! {
        RadioPrimitive {
            value: id.value(),
            disabled: is_blocked,
            "data-plan": id.value(),
            class: PLAN_RADIO,
            if is_picked {
                Thumb { group: thumb, transition: travel }
            }
            span { class: "relative flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] font-medium",
                    "{plan.name}"
                    if is_current {
                        Badge { variant: BadgeVariant::Secondary, "Current" }
                    }
                }
                span { class: "text-muted-foreground text-xs text-pretty", "{line}" }
            }
            span { class: "relative shrink-0 text-[13px] tabular-nums", "{price_line}" }
        }
    }
}

/// One highlight travels to the plan picked; a plan too small for the team stays in place,
/// dimmed.
#[component]
fn PlanChooser(
    state: BillingState,
    on_pick: EventHandler<PlanId>,
    on_switch: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = spring_of(should_reduce_motion());
    let thumb = use_travel_group();
    let picked_id = state.picked_plan_id;
    let current_id = state.plan_id;
    let seats_used = state.used.seats;
    let is_same_plan = picked_id == current_id;
    let switch_state = switch_state_of(state.is_switching_plan);
    let switch_labels = switch_labels_of(plan_of(picked_id));
    let pick = move |value: String| {
        let found = PLANS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(plan) = found {
            on_pick.call(plan.id);
        }
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.call(());
    };
    rsx! {
        div {
            onkeydown: close_on_escape,
            class: "bg-card/70 dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-2",
            RadioGroupPrimitive {
                value: picked_id.value(),
                on_value_change: pick,
                aria_label: "Plans",
                class: "flex flex-col gap-1",
                for plan in PLANS {
                    PlanRadio {
                        key: "{plan.name}",
                        plan: *plan,
                        picked_id,
                        current_id,
                        seats_used,
                        thumb,
                        travel,
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-end gap-2 px-1 pb-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_close.call(()),
                    "Close"
                }
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    state: switch_state,
                    labels: switch_labels,
                    disabled: is_same_plan,
                    onclick: move |_| on_switch.call(()),
                }
            }
        }
    }
}

#[component]
fn CancelConfirm(
    plan_name: &'static str,
    #[props(!optional)] pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    let group_label = format!("Cancel the {plan_name} plan");
    let question = format!("Cancel the {plan_name} plan?");
    let stays_line = format!(
        "It stays active until {RENEWAL_DATE}, then the workspace moves to Starter and keeps 5 seats."
    );
    let is_confirm_pressed = pressed == Some("confirm-cancel");
    let confirm_class = pressed_solid_of(is_confirm_pressed);
    let keep_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.call(());
    };
    rsx! {
        div {
            role: "group",
            "aria-label": group_label,
            onkeydown: keep_on_escape,
            class: "bg-destructive/[0.06] flex flex-col gap-3 rounded-lg p-3",
            p { class: "text-[13px] text-pretty",
                span { class: "font-medium", "{question}" }
                " "
                "{stays_line}"
            }
            div { class: "flex flex-wrap justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-keep-plan": "true",
                    onclick: move |_| on_keep.call(()),
                    "Keep the plan"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_confirm.call(()),
                    class: confirm_class,
                    "Cancel subscription"
                }
            }
        }
    }
}

/// The one featured surface of the page, so it wears the wash.
#[component]
pub fn PlanCard(
    state: BillingState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_toggle_chooser: EventHandler<()>,
    on_pick: EventHandler<PlanId>,
    on_switch: EventHandler<()>,
    on_ask_cancel: EventHandler<()>,
    on_keep: EventHandler<()>,
    on_confirm_cancel: EventHandler<()>,
    on_resume: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let plan = plan_of(state.plan_id);
    let is_cancelling = state.is_cancelling;
    let status = status_of(is_cancelling);
    let plan_title = format!("{} plan", plan.name);
    let price = f64::from(plan.price);
    let renewal_line = renewal_line_of(is_cancelling, plan);
    let is_paid = plan.price > 0;
    let end_label = end_label_of(is_cancelling);
    let end_expanded = end_expanded_of(is_cancelling, state.is_confirming_cancel);
    let end_look = end_look_of(is_cancelling, pressed);
    let surface_class = cn(&[SURFACE, "relative isolate flex flex-col gap-4 p-4 @xl:p-5"]);

    let press_end = move |_: MouseEvent| {
        if is_cancelling {
            on_resume.call(());
            return;
        }
        on_ask_cancel.call(());
    };

    rsx! {
        section { "aria-labelledby": labelled_by, class: surface_class,
            Wash {}
            div { class: "flex flex-wrap items-start gap-x-4 gap-y-3",
                div { class: "flex min-w-0 flex-1 basis-56 flex-col gap-1.5",
                    div { class: "flex flex-wrap items-center gap-2",
                        h3 { id: title_id, class: "flex text-sm font-medium",
                            Swap { swap_key: plan.name, "{plan_title}" }
                        }
                        Badge { variant: status.variant,
                            AnimatedSize {
                                r#as: AnimatedSizeAs::Span,
                                axis: SizeAxis::Width,
                                content_class: "flex",
                                Swap { swap_key: status.key, "{status.label}" }
                            }
                        }
                    }
                    p { class: "flex items-baseline gap-1.5",
                        MotionNumber {
                            value: price,
                            format: WHOLE_DOLLARS,
                            class: "text-2xl leading-8 font-semibold",
                        }
                        span { class: "text-muted-foreground text-xs", "a month" }
                    }
                    p { class: "text-muted-foreground flex text-xs text-pretty",
                        Swap { swap_key: renewal_line.clone(), "{renewal_line}" }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "data-change-plan": "true",
                    aria_expanded: "{state.is_choosing_plan}",
                    onclick: move |_| on_toggle_chooser.call(()),
                    "Change plan"
                }
            }
            Fold { open: state.is_choosing_plan,
                PlanChooser {
                    state: state.clone(),
                    on_pick,
                    on_switch,
                    on_close: on_toggle_chooser,
                }
            }
            if is_paid {
                div { class: "flex flex-col gap-3",
                    div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                        p { class: "text-muted-foreground text-xs", "Prices are illustrative" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            "data-plan-end": "true",
                            aria_expanded: end_expanded,
                            onclick: press_end,
                            class: end_look,
                            AnimatedSize {
                                r#as: AnimatedSizeAs::Span,
                                axis: SizeAxis::Width,
                                content_class: "flex",
                                Swap { swap_key: end_label, "{end_label}" }
                            }
                        }
                    }
                    Fold { open: state.is_confirming_cancel,
                        CancelConfirm {
                            plan_name: plan.name,
                            pressed,
                            on_keep,
                            on_confirm: on_confirm_cancel,
                        }
                    }
                }
            }
        }
    }
}
