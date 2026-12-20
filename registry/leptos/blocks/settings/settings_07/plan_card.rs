use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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
fn Thumb(group: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let thumb = use_travel(group, transition);
    view! { <span aria-hidden="true" node_ref=thumb.node() class=THUMB></span> }
}

fn plan_radio_of(
    plan: Plan,
    picked_id: Memo<PlanId>,
    current_id: Memo<PlanId>,
    seats_used: Memo<f64>,
    thumb: TravelGroup,
    travel: Signal<Transition>,
) -> impl IntoView + use<> {
    let id = plan.id;
    let is_blocked = Signal::derive(move || is_too_small(id, seats_used.get()));
    let thumb_view = move || {
        let is_picked = picked_id.get() == id;
        is_picked.then(|| view! { <Thumb group=thumb transition=travel /> })
    };
    let current_badge = move || {
        let is_current = current_id.get() == id;
        is_current.then(|| view! { <Badge variant=BadgeVariant::Secondary>"Current"</Badge> })
    };
    let line = move || plan_line_of(plan, is_blocked.get(), seats_used.get());
    view! {
        <RadioPrimitive
            value=id.value()
            disabled=is_blocked
            attr:data-plan=id.value()
            class=PLAN_RADIO
        >
            {thumb_view}
            <span class="relative flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] font-medium">
                    {plan.name}
                    {current_badge}
                </span>
                <span class="text-muted-foreground text-xs text-pretty">{line}</span>
            </span>
            <span class="relative shrink-0 text-[13px] tabular-nums">{price_line_of(plan)}</span>
        </RadioPrimitive>
    }
}

/// One highlight travels to the plan picked; a plan too small for the team stays in place,
/// dimmed.
#[component]
fn PlanChooser(
    state: Signal<BillingState>,
    on_pick: Callback<PlanId>,
    on_switch: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let thumb = use_travel_group();
    let picked_id = Memo::new(move |_| state.with(|state| state.picked_plan_id));
    let current_id = Memo::new(move |_| state.with(|state| state.plan_id));
    let seats_used = Memo::new(move |_| state.with(|state| state.used.seats));
    let is_switching = Memo::new(move |_| state.with(|state| state.is_switching_plan));
    let picked_value = Signal::derive(move || picked_id.get().value().to_string());
    let is_same_plan = Signal::derive(move || picked_id.get() == current_id.get());
    let switch_state = Signal::derive(move || switch_state_of(is_switching.get()));
    let switch_labels = Signal::derive(move || switch_labels_of(plan_of(picked_id.get())));
    let pick = move |value: String| {
        let found = PLANS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(plan) = found {
            on_pick.run(plan.id);
        }
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_close.run(());
    };
    // Drawn inside the group, so each radio reads its context.
    let radios = move || {
        let radios = PLANS
            .iter()
            .map(|plan| plan_radio_of(*plan, picked_id, current_id, seats_used, thumb, travel));
        radios.collect_view()
    };
    view! {
        <div
            on:keydown=close_on_escape
            class="bg-card/70 dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-2"
        >
            <RadioGroupPrimitive
                value=picked_value
                on_value_change=pick
                attr:aria-label="Plans"
                class="flex flex-col gap-1"
            >
                {radios}
            </RadioGroupPrimitive>
            <div class="flex flex-wrap items-center justify-end gap-2 px-1 pb-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_close.run(())
                >
                    "Close"
                </Button>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    state=switch_state
                    labels=switch_labels
                    disabled=is_same_plan
                    on_click=move |_| on_switch.run(())
                />
            </div>
        </div>
    }
}

#[component]
fn CancelConfirm(
    plan_name: Signal<&'static str>,
    pressed: Signal<Option<&'static str>>,
    on_keep: Callback<()>,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let group_label = move || format!("Cancel the {} plan", plan_name.get());
    let question = move || format!("Cancel the {} plan?", plan_name.get());
    let stays_line = format!(
        "It stays active until {RENEWAL_DATE}, then the workspace moves to Starter and keeps 5 seats."
    );
    let confirm_class = Signal::derive(move || {
        let is_confirm_pressed = pressed.get() == Some("confirm-cancel");
        pressed_solid_of(is_confirm_pressed).to_string()
    });
    let keep_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.run(());
    };
    view! {
        <div
            role="group"
            aria-label=group_label
            on:keydown=keep_on_escape
            class="bg-destructive/[0.06] flex flex-col gap-3 rounded-lg p-3"
        >
            <p class="text-[13px] text-pretty">
                <span class="font-medium">{question}</span>
                " "
                {stays_line}
            </p>
            <div class="flex flex-wrap justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-keep-plan="true"
                    on_click=move |_| on_keep.run(())
                >
                    "Keep the plan"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Sm
                    on_click=move |_| on_confirm.run(())
                    class=confirm_class
                >
                    "Cancel subscription"
                </Button>
            </div>
        </div>
    }
}

/// The one featured surface of the page, so it wears the wash.
#[component]
pub fn PlanCard(
    state: Signal<BillingState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle_chooser: Callback<()>,
    on_pick: Callback<PlanId>,
    on_switch: Callback<()>,
    on_ask_cancel: Callback<()>,
    on_keep: Callback<()>,
    on_confirm_cancel: Callback<()>,
    on_resume: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let plan = Memo::new(move |_| state.with(|state| plan_of(state.plan_id)));
    let is_cancelling = Memo::new(move |_| state.with(|state| state.is_cancelling));
    let is_choosing = Memo::new(move |_| state.with(|state| state.is_choosing_plan));
    let is_confirming = Memo::new(move |_| state.with(|state| state.is_confirming_cancel));
    let status = Memo::new(move |_| status_of(is_cancelling.get()));
    let status_key = Signal::derive(move || status.get().key.to_string());
    let status_label = move || status.get().label;
    let status_variant = Signal::derive(move || status.get().variant);
    let plan_name = Signal::derive(move || plan.get().name);
    let name_key = Signal::derive(move || plan_name.get().to_string());
    let plan_title = move || format!("{} plan", plan_name.get());
    let price = Signal::derive(move || f64::from(plan.get().price));
    let renewal_line = Signal::derive(move || renewal_line_of(is_cancelling.get(), plan.get()));
    let is_paid = Signal::derive(move || plan.get().price > 0);
    let end_label = Signal::derive(move || end_label_of(is_cancelling.get()).to_string());
    let end_expanded = move || end_expanded_of(is_cancelling.get(), is_confirming.get());
    let end_look = Signal::derive(move || end_look_of(is_cancelling.get(), pressed.get()));
    let choosing_expanded = move || is_choosing.get().to_string();
    let surface_class = cn(&[SURFACE, "relative isolate flex flex-col gap-4 p-4 @xl:p-5"]);

    let press_end = move |_: ev::MouseEvent| {
        if is_cancelling.get_untracked() {
            on_resume.run(());
            return;
        }
        on_ask_cancel.run(());
    };

    view! {
        <section aria-labelledby=labelled_by class=surface_class>
            <Wash />
            <div class="flex flex-wrap items-start gap-x-4 gap-y-3">
                <div class="flex min-w-0 flex-1 basis-56 flex-col gap-1.5">
                    <div class="flex flex-wrap items-center gap-2">
                        <h3 id=title_id class="flex text-sm font-medium">
                            <Swap swap_key=name_key>{plan_title}</Swap>
                        </h3>
                        <Badge variant=status_variant>
                            <AnimatedSize
                                r#as=AnimatedSizeAs::Span
                                axis=SizeAxis::Width
                                content_class="flex"
                            >
                                <Swap swap_key=status_key>{status_label}</Swap>
                            </AnimatedSize>
                        </Badge>
                    </div>
                    <p class="flex items-baseline gap-1.5">
                        <MotionNumber
                            value=price
                            format=WHOLE_DOLLARS
                            class="text-2xl leading-8 font-semibold"
                        />
                        <span class="text-muted-foreground text-xs">"a month"</span>
                    </p>
                    <p class="text-muted-foreground flex text-xs text-pretty">
                        <Swap swap_key=renewal_line>{move || renewal_line.get()}</Swap>
                    </p>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-change-plan="true"
                    attr:aria-expanded=choosing_expanded
                    on_click=move |_| on_toggle_chooser.run(())
                >
                    "Change plan"
                </Button>
            </div>
            <Fold open=is_choosing>
                <PlanChooser
                    state=state
                    on_pick=on_pick
                    on_switch=on_switch
                    on_close=on_toggle_chooser
                />
            </Fold>
            <Show when=move || is_paid.get()>
                <div class="flex flex-col gap-3">
                    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                        <p class="text-muted-foreground text-xs">"Prices are illustrative"</p>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            attr:data-plan-end="true"
                            attr:aria-expanded=end_expanded
                            on_click=press_end
                            class=end_look
                        >
                            <AnimatedSize
                                r#as=AnimatedSizeAs::Span
                                axis=SizeAxis::Width
                                content_class="flex"
                            >
                                <Swap swap_key=end_label>{move || end_label.get()}</Swap>
                            </AnimatedSize>
                        </Button>
                    </div>
                    <Fold open=is_confirming>
                        <CancelConfirm
                            plan_name=plan_name
                            pressed=pressed
                            on_keep=on_keep
                            on_confirm=on_confirm_cancel
                        />
                    </Fold>
                </div>
            </Show>
        </section>
    }
}
