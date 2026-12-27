use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::model::{Order, STEPS, Shop, Stage};

const DOT: &str = "flex size-5 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200 [&_svg]:size-3";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none rtl:origin-right";

const CARD: &str = "outline-none bg-foreground/[0.035] rounded-xl p-4";

fn dot_look_of(is_reached: bool) -> &'static str {
    if is_reached {
        return "bg-primary text-primary-foreground";
    }
    "bg-foreground/[0.08] text-muted-foreground"
}

fn label_look_of(is_reached: bool) -> &'static str {
    if is_reached {
        return "text-foreground text-xs";
    }
    "text-muted-foreground text-xs"
}

fn bar_look_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "scale-x-100";
    }
    "scale-x-0"
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

fn is_reached(stage: Stage, place: usize) -> bool {
    let is_live = stage != Stage::Cancelled;
    is_live && place <= stage.place()
}

fn dot_content_of(stage: Stage, place: usize) -> AnyView {
    if place < stage.place() {
        return view! { <CheckIcon /> }.into_any();
    }
    let number = place + 1;
    number.into_any()
}

#[component]
pub fn StepTrack(stage: Stage) -> impl IntoView {
    let items = STEPS
        .into_iter()
        .enumerate()
        .map(|(place, step)| {
            let has_reached = is_reached(stage, place);
            let bar = (place > 0).then(|| {
                view! {
                    <span
                        aria-hidden="true"
                        class="bg-foreground/10 absolute end-[calc(50%+0.875rem)] top-2.5 h-0.5 w-[calc(100%-1.75rem)] -translate-y-1/2 overflow-hidden rounded-full"
                    >
                        <span class=cn(&[BAR, bar_look_of(has_reached)])></span>
                    </span>
                }
            });
            view! {
                <li
                    aria-current=current_of(step == stage)
                    class="relative flex flex-col items-center gap-1.5"
                >
                    {bar}
                    <span class=cn(
                        &[DOT, dot_look_of(has_reached)],
                    )>{dot_content_of(stage, place)}</span>
                    <span class=label_look_of(has_reached)>{step.label()}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <ol aria-label="Fulfilment steps" class="grid grid-cols-4">
            {items}
        </ol>
    }
}

#[component]
fn PackStep(shop: RwSignal<Shop>) -> impl IntoView {
    let cannot_pack = Signal::derive(move || !shop.with(Shop::can_pack));
    let hint = Memo::new(move |_| shop.with(Shop::pack_hint));
    view! {
        <p class="text-[13px] font-medium">"Pick and pack"</p>
        <p aria-live="polite" class="text-muted-foreground text-xs">
            {move || hint.get()}
        </p>
        <div class="mt-3 flex flex-wrap gap-2">
            <Button disabled=cannot_pack on_click=move |_| shop.update(Shop::pack)>
                "Mark as packed"
            </Button>
            <Button variant=ButtonVariant::Ghost on_click=move |_| shop.update(Shop::cancel)>
                "Cancel order"
            </Button>
        </div>
    }
}

#[component]
fn ShipStep(shop: RwSignal<Shop>) -> impl IntoView {
    let error = Signal::derive(move || shop.with(|shop| shop.tracking_error.clone()));
    let is_invalid = Signal::derive(move || error.get().is_some());
    let draft = Signal::derive(move || shop.with(|shop| shop.tracking_draft.clone()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        shop.update(Shop::ship);
    };
    view! {
        <form novalidate=true on:submit=submit class="flex flex-col gap-3">
            <Field invalid=is_invalid class="gap-0">
                <FieldLabel class="mb-1.5">"Tracking number"</FieldLabel>
                <Input
                    value=draft
                    attr:placeholder="FMP48215500"
                    attr:autocomplete="off"
                    on_value_change=move |text: String| {
                        shop.update(|shop| shop.change_tracking(text));
                    }
                />
                <ErrorPresence error=error />
            </Field>
            <div class="flex flex-wrap gap-2">
                <Button r#type="submit">"Mark as shipped"</Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    on_click=move |_| shop.update(Shop::cancel)
                >
                    "Cancel and restock"
                </Button>
            </div>
        </form>
    }
}

#[component]
fn SettledStep(
    title: &'static str,
    line: String,
    action: Option<&'static str>,
    on_action: Callback<()>,
) -> impl IntoView {
    let button = action.map(|action| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                class="mt-3"
                on_click=move |_| on_action.run(())
            >
                {action}
            </Button>
        }
    });
    view! {
        <p class="text-[13px] font-medium">{title}</p>
        <p class="text-muted-foreground text-xs text-pretty">{line}</p>
        {button}
    }
}

#[component]
pub fn FulfilmentCard(shop: RwSignal<Shop>, order: Order) -> impl IntoView {
    let tracking = order.tracking.unwrap_or_default();
    let step = match order.stage {
        Stage::New => view! { <PackStep shop=shop /> }.into_any(),
        Stage::Packed => view! { <ShipStep shop=shop /> }.into_any(),
        Stage::Shipped => view! {
            <SettledStep
                title="On the way"
                line=format!("Fenmark Post, {tracking}")
                action=Some("Mark as delivered")
                on_action=Callback::new(move |()| shop.update(Shop::deliver))
            />
        }
        .into_any(),
        Stage::Delivered => view! {
            <SettledStep
                title="Delivered"
                line=format!("Nothing left to do. The parcel was {tracking}.")
                action=None
                on_action=Callback::new(move |()| {})
            />
        }
        .into_any(),
        Stage::Cancelled => view! {
            <SettledStep
                title="Cancelled"
                line="Its items are free for other orders.".to_string()
                action=Some("Reopen order")
                on_action=Callback::new(move |()| shop.update(Shop::reopen))
            />
        }
        .into_any(),
    };
    view! {
        <div tabindex="-1" data-fulfilment="true" class=CARD>
            <AnimatedSize content_class="flex flex-col gap-0.5">{step}</AnimatedSize>
        </div>
    }
}
