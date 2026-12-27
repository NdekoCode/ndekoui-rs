use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, MinusIcon, PlusIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::mesh::mesh_of;
use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{
    Callout, CalloutTone, INSET, Outcome, SURFACE, morph_state_of, use_work,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::status_orb::StatusOrbTone;

const PAY_MS: u64 = 1500;

const TICKET_CENTS: i64 = 4_800;

const MOST_SEATS: i64 = 6;

const FRAME: &str =
    "relative flex min-h-[34rem] w-full max-w-sm flex-col overflow-hidden rounded-2xl";

const ART: &str = "mesh-fill block h-40 w-full shrink-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Ready,
    Refused,
    Paid,
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("card", "Card"),
        Segment::new("bank", "Bank"),
        Segment::new("credit", "Credit"),
    ]
}

fn method_name_of(method: &str) -> &'static str {
    match method {
        "bank" => "Alderbank, ends in 0871",
        "credit" => "Harbor credit, $20.00 left",
        _ => "Visa, ends in 4242",
    }
}

fn method_note_of(method: &str) -> &'static str {
    match method {
        "bank" => "Taken from your account in 2 days",
        "credit" => "Your credit does not cover this order",
        _ => "Taken right away",
    }
}

fn stage_after(method: &str) -> Stage {
    if method == "credit" {
        return Stage::Refused;
    }
    Stage::Paid
}

fn seats_words_of(seats: i64) -> String {
    let count = usize::try_from(seats).unwrap_or(1);
    count_of(count, "seat", None)
}

const TOUR: &str = "harbor kayak tour";

fn art_style() -> String {
    mesh_of(TOUR).css()
}

#[component]
pub fn Payment05() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let seats = RwSignal::new(2_i64);
    let method = RwSignal::new("card".to_string());
    let stage = RwSignal::new(Stage::Ready);
    let is_paying = RwSignal::new(false);
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let total = move || money_of_cents(TICKET_CENTS * seats.get());
    let is_paid = Memo::new(move |_| stage.get() == Stage::Paid);
    let is_refused = Signal::derive(move || stage.get() == Stage::Refused);
    let has_least = Signal::derive(move || seats.get() <= 1 || is_paid.get());
    let has_most = Signal::derive(move || seats.get() >= MOST_SEATS || is_paid.get());
    let state = Signal::derive(move || morph_state_of(is_paying.get()));
    let labels =
        Signal::derive(move || MorphLabels::new(format!("Pay {}", total()), "Paying", "Paid"));

    use_work(is_paying, PAY_MS, move || {
        stage.set(stage_after(&method.get_untracked()));
    });

    let close = move || {
        is_open.set(false);
        is_paying.set(false);
        if stage.get_untracked() == Stage::Refused {
            stage.set(Stage::Ready);
        }
    };
    let on_close = Callback::new(move |_: ()| close());
    let open = Callback::new(move |_: ev::MouseEvent| is_open.set(true));
    let remove_seat = Callback::new(move |_: ev::MouseEvent| seats.update(|seats| *seats -= 1));
    let add_seat = Callback::new(move |_: ev::MouseEvent| seats.update(|seats| *seats += 1));
    let pay = Callback::new(move |_: ev::MouseEvent| {
        stage.set(Stage::Ready);
        is_paying.set(true);
    });
    let restart = Callback::new(move |_: ev::MouseEvent| {
        close();
        stage.set(Stage::Ready);
    });
    let change_method = move |next: String| {
        if is_paying.get_untracked() {
            return;
        }
        stage.set(Stage::Ready);
        method.set(next);
    };
    let page_button = move || {
        if is_paid.get() {
            return view! {
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=open>
                    <CheckIcon />
                    "See the receipt"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button size=ButtonSize::Lg on_click=open>
                "Book now"
            </Button>
        }
        .into_any()
    };
    let paid_view = move || {
        let words = Signal::derive(move || {
            let seats = seats_words_of(seats.get());
            format!("{seats}, {}. The receipt is in your inbox.", total())
        });
        view! {
            <Outcome tone=StatusOrbTone::Success title="Your seats are booked" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Book again"
                </Button>
            </Outcome>
        }
    };
    let pay_view = move || {
        view! {
            <Segments
                value=method
                segments=segments()
                label="Pay with"
                class="w-full"
                item_class="flex-1"
                on_value_change=change_method
            />
            <div class="flex flex-col items-center gap-0.5 py-2">
                <span class="text-3xl font-semibold tabular-nums">{total}</span>
                <span class="text-muted-foreground text-xs">
                    {move || seats_words_of(seats.get())}
                </span>
            </div>
            <div class=INSET>
                <p class="truncate text-[13px] font-medium">
                    {move || method_name_of(&method.get())}
                </p>
                <p class="text-muted-foreground text-xs">
                    {move || method_note_of(&method.get())}
                </p>
            </div>
            <Fold open=is_refused>
                <div role="alert">
                    <Callout tone=CalloutTone::Danger>
                        "The payment was refused and nothing was taken. Choose another way to pay."
                    </Callout>
                </div>
            </Fold>
            <MorphButton
                state=state
                labels=labels
                size=ButtonSize::Lg
                class="w-full"
                on_click=pay
            />
            <p class="text-muted-foreground text-center text-xs text-pretty">
                "Free to cancel until the day before."
            </p>
        }
    };
    let sheet_body = move || {
        if is_paid.get() {
            return paid_view().into_any();
        }
        pay_view().into_any()
    };

    view! {
        <div class=cn(&[SURFACE, FRAME])>
            <span
                aria-hidden="true"
                data-slot="mesh-tile"
                data-seed=TOUR
                class=ART
                style=art_style()
            ></span>
            <div class="flex flex-1 flex-col gap-4 p-5">
                <div class="flex flex-col gap-1">
                    <h3 class="text-base font-medium text-balance">
                        "Kayak tour of the old harbor"
                    </h3>
                    <p class="text-muted-foreground text-[13px] text-pretty">
                        "Saturday at 9:00, two hours on calm water with a guide."
                    </p>
                </div>
                <div class="flex items-center justify-between gap-3">
                    <span class="text-[13px]">"Seats"</span>
                    <div class="flex items-center gap-2">
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::IconSm
                            class="rounded-md"
                            attr:aria-label="One seat less"
                            disabled=has_least
                            on_click=remove_seat
                        >
                            <MinusIcon class="size-3.5" />
                        </Button>
                        <span
                            aria-live="polite"
                            class="w-5 text-center text-[13px] tabular-nums"
                        >
                            {move || seats.get()}
                        </span>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::IconSm
                            class="rounded-md"
                            attr:aria-label="One seat more"
                            disabled=has_most
                            on_click=add_seat
                        >
                            <PlusIcon class="size-3.5" />
                        </Button>
                    </div>
                </div>
                <div class="mt-auto flex items-center justify-between gap-3">
                    <span class="text-lg font-semibold tabular-nums">{total}</span>
                    {page_button}
                </div>
            </div>
            <InlineSheet
                side=InlineSheetSide::Bottom
                is_open=is_open
                on_close=on_close
                labelled_by=labelled_by
                close_label="Close the payment"
            >
                <div class="flex flex-col gap-4 p-5">
                    <h4 id=title_id class="text-sm font-medium">
                        "Pay Harbor Tours"
                    </h4>
                    {sheet_body}
                </div>
            </InlineSheet>
        </div>
    }
}
