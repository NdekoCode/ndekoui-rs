use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::button::Button;
use crate::components::ui::sortable::Sortable;

use super::parts::looks::CARD;

const WISHES: [&str; 5] = [
    "Open on Mondays",
    "Smaller loaves",
    "A coffee counter",
    "Order from your phone",
    "Bread for the dog",
];

const KEPT: usize = 3;

const PLACES: [&str; 5] = ["First", "Second", "Third", "", ""];

fn first_wishes() -> Vec<&'static str> {
    WISHES.to_vec()
}

fn place_in(wishes: &[&'static str], wish: &str) -> usize {
    let mut places = wishes.iter();
    let found = places.position(|kept| *kept == wish);
    found.unwrap_or_default()
}

fn place_class_of(place: usize) -> &'static str {
    if place < KEPT {
        return "bg-primary text-primary-foreground";
    }
    "bg-foreground/[0.06] text-muted-foreground"
}

fn text_class_of(place: usize) -> &'static str {
    if place < KEPT {
        return "font-medium";
    }
    "text-muted-foreground"
}

fn number_of(place: usize) -> String {
    (place + 1).to_string()
}

fn summary_of(wishes: &[&'static str]) -> String {
    let top = &wishes[..KEPT];
    format!("Your top three: {}.", top.join(", "))
}

const NUMBER: &str = "flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-semibold tabular-nums transition-colors duration-200";

fn wish_row(wish: &'static str, wishes: RwSignal<Vec<&'static str>>) -> AnyView {
    view! {
        <div class="flex h-11 min-w-0 flex-1 items-center gap-3 pe-3">
            <span class=move || cn(&[NUMBER, place_class_of(place_in(&wishes.read(), wish))])>
                {move || number_of(place_in(&wishes.read(), wish))}
            </span>
            <span
                class=move || cn(&["min-w-0 flex-1 truncate text-[13px]", text_class_of(place_in(&wishes.read(), wish))])
            >
                {wish}
            </span>
            <span class="text-muted-foreground text-xs">
                {move || PLACES[place_in(&wishes.read(), wish)]}
            </span>
        </div>
    }.into_any()
}

#[component]
pub fn Questionnaire04() -> impl IntoView {
    let wishes = RwSignal::new(first_wishes());
    let is_sent = RwSignal::new(false);
    let reorder = move |next: Vec<&'static str>| {
        wishes.set(next);
        is_sent.set(false);
    };
    view! {
        <section aria-label="Put the wishes in order" class=cn(&[CARD, "max-w-md gap-4 p-5"])>
            <div class="flex flex-col gap-1">
                <h3 class="text-base font-semibold text-balance">"What should we do first?"</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Drag the lines, or focus a handle and use the arrow keys. Only the first three count."
                </p>
            </div>
            <Sortable
                items=wishes
                aria_label="Wishes in order"
                has_handle=true
                on_reorder={ move |next: Vec<&'static str>| reorder(next) }
                get_key=move |wish: &'static str| wish.to_string()
                get_label=move |wish: &'static str| wish.to_string()
                render_item=move |wish: &'static str| wish_row(wish, wishes)
            />
            <div class="flex items-center gap-2">
                <p role="status" class="text-muted-foreground min-w-0 flex-1 text-xs text-pretty">
                    {move || summary_of(&wishes.read())}
                </p>
                <Show
                    when=move || *is_sent.read()
                    fallback=move || {
                        view! {
                            <Button on_click=move |_: ev::MouseEvent| is_sent.set(true)>
                                "Send my order"
                            </Button>
                        }
                    }
                >
                    <p class="text-success-foreground flex h-9 items-center gap-1.5 text-[13px]">
                        <CheckIcon class="size-4" />
                        "Sent"
                    </p>
                </Show>
            </div>
        </section>
    }
}
