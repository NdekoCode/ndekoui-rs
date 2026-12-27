use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::looks::PANEL_TITLE;
use super::model::{Desk, OrderKind, Side};

const SHARES_OF_MOST: [i64; 4] = [25, 50, 75, 100];

fn side_segments() -> Vec<Segment> {
    vec![
        Segment::new(Side::Buy.id(), Side::Buy.label()),
        Segment::new(Side::Sell.id(), Side::Sell.label()),
    ]
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new(OrderKind::Market.id(), "Market"),
        Segment::new(OrderKind::Limit.id(), "Limit"),
    ]
}

#[component]
fn LimitField(desk: RwSignal<Desk>) -> impl IntoView {
    let limit = Signal::derive(move || desk.with(|desk| desk.limit.clone()));
    let limit_error = Signal::derive(move || desk.with(|desk| desk.limit_error.clone()));
    let is_invalid = Signal::derive(move || limit_error.get().is_some());
    view! {
        <Field invalid=is_invalid class="gap-0">
            <FieldLabel class="mb-1.5">"Limit price"</FieldLabel>
            <Input
                value=limit
                attr:inputmode="decimal"
                attr:autocomplete="off"
                class="tabular-nums"
                on_value_change=move |text: String| desk.update(|desk| desk.change_limit(text))
            />
            <ErrorPresence error=limit_error />
        </Field>
    }
}

#[component]
pub fn Ticket(desk: RwSignal<Desk>) -> impl IntoView {
    let side = Signal::derive(move || desk.with(|desk| desk.side.id().to_string()));
    let kind = Signal::derive(move || desk.with(|desk| desk.kind.id().to_string()));
    let is_limit = Memo::new(move |_| desk.with(|desk| desk.kind == OrderKind::Limit));
    let shares = Signal::derive(move || desk.with(|desk| desk.shares.clone()));
    let shares_error = Signal::derive(move || desk.with(|desk| desk.shares_error.clone()));
    let is_invalid = Signal::derive(move || shares_error.get().is_some());
    let hint = Memo::new(move |_| desk.with(Desk::ticket_hint));
    let estimate = Memo::new(move |_| desk.with(Desk::estimate));
    let submit_label = Memo::new(move |_| desk.with(Desk::submit_label));
    let sides = Signal::derive(side_segments);
    let kinds = Signal::derive(kind_segments);
    let change_side = Callback::new(move |id: String| {
        desk.update(|desk| desk.change_side(&id));
    });
    let change_kind = Callback::new(move |id: String| {
        desk.update(|desk| desk.change_kind(&id));
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        desk.update(Desk::submit);
    };
    let parts = SHARES_OF_MOST
        .into_iter()
        .map(|percent| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Sm
                    on_click=move |_| desk.update(|desk| desk.use_share(percent))
                >
                    {percent}
                    "%"
                </Button>
            }
        })
        .collect_view();
    view! {
        <h2 class=PANEL_TITLE>"Order ticket"</h2>
        <form novalidate=true on:submit=submit class="flex flex-col gap-3 px-3 pb-3">
            <div class="grid grid-cols-2 gap-2">
                <Segments
                    label="Side"
                    value=side
                    segments=sides
                    on_value_change=change_side
                    class="w-full"
                    item_class="flex-1"
                />
                <Segments
                    label="Order type"
                    value=kind
                    segments=kinds
                    on_value_change=change_kind
                    class="w-full"
                    item_class="flex-1"
                />
            </div>
            <Field invalid=is_invalid class="gap-0">
                <FieldLabel class="mb-1.5">"Shares"</FieldLabel>
                <Input
                    value=shares
                    attr:inputmode="numeric"
                    attr:autocomplete="off"
                    class="tabular-nums"
                    on_value_change=move |text: String| {
                        desk.update(|desk| desk.change_shares(text));
                    }
                />
                <ErrorPresence error=shares_error />
            </Field>
            <div
                role="group"
                aria-label="Part of what you can trade"
                class="grid grid-cols-4 gap-1"
            >
                {parts}
            </div>
            <Show when=move || is_limit.get()>
                <LimitField desk=desk />
            </Show>
            <div class="flex flex-col gap-1 text-xs">
                <p class="flex justify-between">
                    <span class="text-muted-foreground">"Estimated total"</span>
                    <span class="font-medium tabular-nums">{move || estimate.get()}</span>
                </p>
                <p class="text-muted-foreground tabular-nums">{move || hint.get()}</p>
            </div>
            <Button r#type="submit" class="w-full">
                {move || submit_label.get()}
            </Button>
        </form>
    }
}
