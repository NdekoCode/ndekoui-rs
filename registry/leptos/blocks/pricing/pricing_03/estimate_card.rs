use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::InfoIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{BillingPeriod, SECTION};
use super::pricing_model::{
    CapNotice, Estimate, MONEY_FORMAT, format_money, format_rate, period_order_of,
    yearly_seat_bill_of,
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The card's only link: the start, where the focus goes after the fix.
const START_LINK: &str = "a";

/// The amount keeps its place while its digits roll; only a change of
/// period rolls the words around it.
fn billing_words_of(period: BillingPeriod, yearly_bill: Signal<f64>) -> Vec<WordRollWord> {
    if period == BillingPeriod::Monthly {
        return vec!["Billed".into(), "every".into(), "month".into()];
    }
    let bill = yearly_bill.get();
    let text = format_money(bill);
    let amount = WordRollWord::node("yearly-bill", text, move || {
        view! { <MotionNumber value=yearly_bill format=MONEY_FORMAT /> }
    });
    vec![
        "Seats".into(),
        "billed".into(),
        amount,
        "once".into(),
        "a".into(),
        "year".into(),
    ]
}

/// The notice that shows, or the last one while it folds away.
fn kept_notice_of(
    current: Option<CapNotice>,
    last: Option<&Option<CapNotice>>,
) -> Option<CapNotice> {
    if current.is_some() {
        return current;
    }
    let last = last?;
    *last
}

/// Puts the focus on the card's start link.
fn focus_start(card: NodeRef<html::Section>) {
    let Some(card) = card.get_untracked() else {
        return;
    };
    let Ok(Some(link)) = card.query_selector(START_LINK) else {
        return;
    };
    let Ok(link) = link.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = link.focus();
}

#[component]
fn Line(term: &'static str, detail: AnyView, children: Children) -> impl IntoView {
    view! {
        <div class="flex items-start justify-between gap-3">
            <dt class="flex min-w-0 flex-col gap-0.5">
                <span>{term}</span>
                <span class="text-muted-foreground text-xs tabular-nums">{detail}</span>
            </dt>
            <dd class="font-medium tabular-nums">{children()}</dd>
        </div>
    }
}

#[component]
fn Notice(notice: CapNotice, is_fix_pressed: Signal<bool>, on_fix: Callback<()>) -> impl IntoView {
    let total = format_money(notice.total);
    let name = notice.plan.name;
    let seats = notice.seats;
    let sentence = format!(
        "{name} holds up to {seats} seats. With {seats} seats there, your month comes to {total}."
    );
    let action = format!("Use {seats} seats on {name}");
    let classes = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_fix_pressed.get());
        cn(&["ms-6 self-start", pressed])
    });
    view! {
        <div class="pt-4">
            <div class="bg-info/10 flex flex-col gap-2.5 rounded-lg p-3">
                <p class="flex gap-2 text-[13px] text-pretty">
                    <InfoIcon class="text-info-foreground mt-0.5 size-4 shrink-0" />
                    <span>{sentence}</span>
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| on_fix.run(())
                    class=classes
                >
                    {action}
                </Button>
            </div>
        </div>
    }
}

/// The month on the plan that fits, line by line, with the seat-cap notice
/// and its fix.
#[component]
pub fn EstimateCard(
    #[prop(into)] estimate: Signal<Estimate>,
    #[prop(into)] period: Signal<BillingPeriod>,
    #[prop(into)] notice: Signal<Option<CapNotice>>,
    #[prop(into)] is_fix_pressed: Signal<bool>,
    on_fix: Callback<()>,
) -> impl IntoView {
    let card = NodeRef::<html::Section>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_notice = Signal::derive(move || notice.with(Option::is_some));
    let presence = use_presence(has_notice, presence_motion);
    let shown_notice = Memo::new(move |last| kept_notice_of(notice.get(), last));
    let title = Signal::derive(move || {
        let name = estimate.with(|estimate| estimate.plan.name);
        format!("Your month on {name}")
    });
    let action = Signal::derive(move || {
        let name = estimate.with(|estimate| estimate.plan.name);
        format!("Start with {name}")
    });
    let seats = Signal::derive(move || estimate.with(|estimate| estimate.seats));
    let seat_price = Signal::derive(move || estimate.with(|estimate| estimate.seat_price));
    let seat_cost = Signal::derive(move || estimate.with(|estimate| estimate.seat_cost));
    let recorded_hours = Signal::derive(move || estimate.with(|estimate| estimate.recorded_hours));
    let included_hours = Signal::derive(move || estimate.with(|estimate| estimate.included_hours));
    let extra_hours = Signal::derive(move || estimate.with(|estimate| estimate.extra_hours));
    let extra_cost = Signal::derive(move || estimate.with(|estimate| estimate.extra_cost));
    let total = Signal::derive(move || estimate.with(|estimate| estimate.total));
    let extra_hour_price = move || {
        let price = estimate.with(|estimate| estimate.plan.price_per_extra_hour);
        format_rate(price)
    };
    let yearly_bill = Signal::derive(move || estimate.with(yearly_seat_bill_of));
    let billing_words = Signal::derive(move || billing_words_of(period.get(), yearly_bill));
    let period_order = Signal::derive(move || period_order_of(period.get()));
    // The fix folds the notice away with the button that was pressed: the
    // focus goes on to the next action.
    let fix_by_hand = Callback::new(move |()| {
        on_fix.run(());
        focus_start(card);
    });
    let notice_view = move || {
        let shown = shown_notice.get();
        shown.map(|notice| {
            view! { <Notice notice=notice is_fix_pressed=is_fix_pressed on_fix=fix_by_hand /> }
        })
    };
    let seats_detail = view! {
        <MotionNumber value=seats />
        " × "
        <MotionNumber value=seat_price format=MONEY_FORMAT />
    };
    let hours_detail = view! {
        <MotionNumber value=included_hours />
        " included with the seats"
    };
    let extra_detail = view! {
        <MotionNumber value=extra_hours />
        " × "
        {extra_hour_price}
    };
    view! {
        <section node_ref=card aria-label="Your estimate" class=CARD>
            <div class="flex items-center justify-between gap-3">
                <h3 class="min-w-0 text-sm font-medium">
                    <WordRoll text=title />
                </h3>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </div>
            <dl class="mt-4 flex flex-col gap-3 text-[13px]">
                <Line term="Seats" detail=seats_detail.into_any()>
                    <MotionNumber value=seat_cost format=MONEY_FORMAT />
                </Line>
                <Line term="Hours recorded" detail=hours_detail.into_any()>
                    <MotionNumber value=recorded_hours suffix=" h" />
                </Line>
                <Line term="Extra hours" detail=extra_detail.into_any()>
                    <MotionNumber value=extra_cost format=MONEY_FORMAT />
                </Line>
            </dl>
            <div class="bg-foreground/[0.04] mt-4 flex flex-col gap-1 rounded-lg p-3">
                <div class="flex items-baseline justify-between gap-3">
                    <span class="text-[13px]">"Total per month"</span>
                    <MotionNumber
                        value=total
                        format=MONEY_FORMAT
                        class="text-[1.75rem] leading-none font-semibold"
                    />
                </div>
                <p class="text-muted-foreground text-xs tabular-nums">
                    <WordRoll words=billing_words value=period_order />
                </p>
            </div>
            <Show when=move || presence.is_mounted()>
                <div
                    class="overflow-hidden"
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    {notice_view}
                </div>
            </Show>
            <Button size=ButtonSize::Lg href="#" class="mt-5 w-full">
                <WordRoll text=action />
            </Button>
            <p class="text-muted-foreground mt-3 text-xs text-pretty">{SECTION.footnote}</p>
        </section>
    }
}
