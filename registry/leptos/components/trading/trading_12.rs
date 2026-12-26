use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BellIcon, TrashIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use super::parts::live::use_live_board;
use super::parts::panel::{Panel, SIMULATED};
use super::parts::ticket::price_from;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::{figure_of, percent_change_of, signed_percent_of};
use crate::components::ui::switch::Switch;

const SYMBOL: &str = "ORTL";

const REACH: f64 = 15.0;

const ALERT_ROW: &str = "flex min-h-12 items-center gap-3 rounded-md px-2 transition-[opacity,background-color] duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
}

fn direction_from(id: &str) -> Direction {
    if id == "below" {
        return Direction::Below;
    }
    Direction::Above
}

fn direction_id_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "above",
        Direction::Below => "below",
    }
}

fn direction_verb_of(direction: Direction) -> &'static str {
    match direction {
        Direction::Above => "Rises to",
        Direction::Below => "Falls to",
    }
}

fn direction_segments() -> Vec<Segment> {
    vec![
        Segment::new("above", "Rises to"),
        Segment::new("below", "Falls to"),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PriceAlert {
    id: u32,
    direction: Direction,
    price: f64,
    is_on: bool,
}

const FIRST_ALERTS: [PriceAlert; 2] = [
    PriceAlert {
        id: 1,
        direction: Direction::Above,
        price: 80.0,
        is_on: true,
    },
    PriceAlert {
        id: 2,
        direction: Direction::Below,
        price: 68.5,
        is_on: false,
    },
];

fn target_of(last: f64, percent: f64) -> f64 {
    let target = last * (1.0 + percent / 100.0);
    (target * 100.0).round() / 100.0
}

fn first_percent_of(direction: Direction) -> f64 {
    match direction {
        Direction::Above => 5.0,
        Direction::Below => -5.0,
    }
}

fn problem_of(
    price: Option<f64>,
    direction: Direction,
    last: f64,
    alerts: &[PriceAlert],
) -> Option<String> {
    let Some(price) = price else {
        return Some("Enter a price above zero".to_string());
    };
    let last_text = figure_of(last, 2);
    if direction == Direction::Above && price <= last {
        return Some(format!("Choose a price above {last_text}"));
    }
    if direction == Direction::Below && price >= last {
        return Some(format!("Choose a price below {last_text}"));
    }
    let is_known = alerts
        .iter()
        .any(|alert| alert.direction == direction && alert.price == price);
    if is_known {
        return Some("You already watch this price".to_string());
    }
    None
}

fn next_id_of(alerts: &[PriceAlert]) -> u32 {
    let highest = alerts.iter().map(|alert| alert.id).max();
    highest.unwrap_or(0) + 1
}

fn alert_words_of(alert: &PriceAlert) -> String {
    let verb = direction_verb_of(alert.direction);
    let price = figure_of(alert.price, 2);
    format!("{verb} {price}")
}

fn distance_words_of(price: f64, last: f64) -> String {
    let percent = percent_change_of(last, price);
    let text = signed_percent_of(percent);
    format!("{text} from the last price")
}

fn alert_row(
    first: PriceAlert,
    alerts: RwSignal<Vec<PriceAlert>>,
    last: Signal<f64>,
) -> impl IntoView {
    let words = alert_words_of(&first);
    let switch_label = format!("{SYMBOL}: {words}");
    let delete_label = format!("Delete the alert: {words}");
    let is_on = Signal::derive(move || {
        alerts.with(|alerts| {
            alerts
                .iter()
                .any(|alert| alert.id == first.id && alert.is_on)
        })
    });
    let turn = move |is_on: bool| {
        alerts.update(|alerts| {
            for alert in alerts.iter_mut() {
                if alert.id == first.id {
                    alert.is_on = is_on;
                }
            }
        });
    };
    let delete = move |_: ev::MouseEvent| {
        alerts.update(|alerts| alerts.retain(|alert| alert.id != first.id));
    };
    view! {
        <li class=ALERT_ROW>
            <Switch checked=is_on on_checked_change=turn attr:aria-label=switch_label />
            <span class="flex min-w-0 flex-1 flex-col tabular-nums">
                <span class="text-[13px] font-medium">{words}</span>
                <span class="text-muted-foreground text-xs">
                    {move || distance_words_of(first.price, last.get())}
                </span>
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                on_click=delete
                attr:aria-label=delete_label
            >
                <TrashIcon class="size-3.5" />
            </Button>
        </li>
    }
}

#[component]
pub fn Trading12() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let last = Signal::derive(move || board.with(|board| board.price(SYMBOL)));
    let direction = RwSignal::new(Direction::Above);
    let first_target = target_of(last.get_untracked(), 5.0);
    let price_text = RwSignal::new(format!("{first_target:.2}"));
    let alerts = RwSignal::new(FIRST_ALERTS.to_vec());
    let price = Memo::new(move |_| price_text.with(|text| price_from(text)));
    let problem = Memo::new(move |_| {
        let price = price.get();
        let direction = direction.get();
        let last = last.get();
        alerts.with(|alerts| problem_of(price, direction, last, alerts))
    });
    let has_problem = Signal::derive(move || problem.with(Option::is_some));
    let slider_value = Signal::derive(move || {
        let last = last.get();
        let percent = price
            .get()
            .map_or(0.0, |price| percent_change_of(last, price));
        vec![percent.clamp(-REACH, REACH)]
    });
    let change_direction = move |id: String| {
        let next = direction_from(&id);
        direction.set(next);
        let target = target_of(last.get_untracked(), first_percent_of(next));
        price_text.set(format!("{target:.2}"));
    };
    let slide = move |values: Vec<f64>| {
        let percent = values.first().copied().unwrap_or(0.0);
        let mut next = Direction::Above;
        if percent < 0.0 {
            next = Direction::Below;
        }
        direction.set(next);
        let target = target_of(last.get_untracked(), percent);
        price_text.set(format!("{target:.2}"));
    };
    let create = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if has_problem.get_untracked() {
            return;
        }
        let Some(price) = price.get_untracked() else {
            return;
        };
        let id = alerts.with_untracked(|alerts| next_id_of(alerts));
        let alert = PriceAlert {
            id,
            direction: direction.get_untracked(),
            price,
            is_on: true,
        };
        alerts.update(|alerts| alerts.insert(0, alert));
        let words = alert_words_of(&alert);
        toast::success(format!("{SYMBOL}: {words}"), ToastOptions::new());
    };
    let direction_id = Signal::derive(move || direction_id_of(direction.get()).to_string());
    let distance = move || {
        let last = last.get();
        distance_words_of(price.get().unwrap_or(last), last)
    };
    let thumb_labels = vec!["Distance from the last price, in percent".to_string()];
    view! {
        <Panel title="Price alert" note=SIMULATED class="max-w-sm">
            <form novalidate=true on:submit=create class="flex flex-col gap-4 px-4 pb-4">
                <p class="text-[13px] tabular-nums">
                    <span class="text-muted-foreground">
                        {format!("Tell me when {SYMBOL}, now at ")}
                    </span>
                    <span class="font-medium">{move || figure_of(last.get(), 2)}</span>
                </p>
                <Segments
                    value=direction_id
                    segments=direction_segments()
                    label="Condition"
                    class="w-full"
                    on_value_change=change_direction
                />
                <Field invalid=has_problem class="gap-0">
                    <FieldLabel class="mb-1.5">"Price"</FieldLabel>
                    <Input
                        attr:inputmode="decimal"
                        attr:autocomplete="off"
                        class="tabular-nums"
                        value=price_text
                        on_value_change=move |text: String| price_text.set(text)
                    />
                    <ErrorPresence error=problem />
                </Field>
                <div class="flex flex-col gap-2">
                    <Slider
                        value=slider_value
                        min=-REACH
                        max=REACH
                        step=0.5
                        thumb_labels=thumb_labels
                        on_value_change=slide
                    />
                    <p class="text-muted-foreground text-center text-xs tabular-nums">{distance}</p>
                </div>
                <Button r#type="submit" size=ButtonSize::Lg disabled=has_problem>
                    <BellIcon />
                    "Create alert"
                </Button>
            </form>
            <AnimatedSize>
                <ul class="flex flex-col px-2 pb-2">
                    <Show when=move || alerts.with(Vec::is_empty)>
                        <li class="text-muted-foreground px-2 py-3 text-[13px]">
                            {format!("No alerts on {SYMBOL} yet")}
                        </li>
                    </Show>
                    <For each=move || alerts.get() key=|alert| alert.id let:alert>
                        {alert_row(alert, alerts, last)}
                    </For>
                </ul>
            </AnimatedSize>
        </Panel>
    }
}
