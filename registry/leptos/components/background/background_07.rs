use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use leptos::web_sys::js_sys;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::demo_band::DemoBand;
use super::parts::hue::DEFAULT_HUE;
use super::parts::loops::land_transitions;
use super::parts::showing::use_showing;
use super::parts::use_cells::use_cells;
use crate::components::ui::button::Button;
use crate::components::ui::chat_motion::Swap;

const DEFAULT_CELL: f64 = 40.0;

const MIN_CELL: f64 = 8.0;

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A line a hairline wide, moved half a hairline so it lands on whole
/// pixels.
const LINE_STYLE: &str = "stroke-width:var(--hairline, 1px);transform:translate(calc(var(--hairline, 1px) / 2), calc(var(--hairline, 1px) / 2))";

/// A dashed grid draws this many dashes along the side of a cell.
const DASHES_PER_CELL: f64 = 5.0;

const DASH_PARTS: f64 = DASHES_PER_CELL * 2.0;

const FADE_MASK: &str = "[mask-image:radial-gradient(ellipse_at_center,black_30%,transparent_78%)]";

const LIT_FILL: &str = "color-mix(in oklab, currentColor 16%, transparent)";

const LIT_CELL: &str = "absolute top-px left-px opacity-0 transition-opacity duration-700 ease-(--ease-out-strong) will-change-[opacity]";

/// Where a lit square rests, as a share of the grid's width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rest {
    x: f64,
    y: f64,
}

/// Where the four lit cells rest at first, and under reduced motion.
const RESTS: [Rest; 4] = [
    Rest { x: 0.2, y: 0.32 },
    Rest { x: 0.42, y: 0.7 },
    Rest { x: 0.63, y: 0.24 },
    Rest { x: 0.82, y: 0.62 },
];

/// Milliseconds a lit cell takes to fade out before it lands elsewhere.
const FADE_MS: u64 = 700;

/// Milliseconds a lit cell rests before the next one leaves.
const REST_MS: u64 = 1100;

/// A new place keeps this share of the box from each edge.
const EDGE_MARGIN: f64 = 0.06;

const BOTH_MARGINS: f64 = EDGE_MARGIN * 2.0;

const PLACE_ROOM: f64 = 1.0 - BOTH_MARGINS;

/// Draws for a free cell before the last one drawn is taken anyway.
const PLACE_TRIES: usize = 8;

const RADIANS_PER_DEGREE: f64 = std::f64::consts::PI / 180.0;

/// A cell of the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    column: f64,
    row: f64,
}

fn dashes_of(is_dashed: bool, cell: f64) -> Option<String> {
    if !is_dashed {
        return None;
    }
    let dash = cell / DASH_PARTS;
    Some(format!("{dash} {dash}"))
}

/// The cell of the leaning grid under an aim: the grid is twice as wide as
/// the box, centred, and leans round the middle of its height.
fn cell_at(host: &HtmlElement, aim: Rest, cell: f64, skew: f64) -> Place {
    let width = f64::from(host.client_width());
    let height = f64::from(host.client_height());
    let half_width = width / 2.0;
    let half_height = height / 2.0;
    let x = aim.x * width;
    let y = aim.y * height;
    let radians = skew * RADIANS_PER_DEGREE;
    let lean = radians.tan();
    let from_middle = y - half_height;
    let leaned = from_middle * lean;
    let from_grid_edge = x + half_width;
    let along = from_grid_edge - leaned;
    let column = (along / cell).floor();
    let row = (y / cell).floor();
    Place { column, row }
}

fn lit_style_of(side: f64) -> String {
    format!("width:{side}px;height:{side}px;background-color:{LIT_FILL}")
}

fn set_style(square: &HtmlElement, property: &str, value: &str) {
    let style = square.style();
    let _ = style.set_property(property, value);
}

fn put(square: &HtmlElement, place: Place, cell: f64) {
    let x = place.column * cell;
    let y = place.row * cell;
    let transform = format!("translate({x}px, {y}px)");
    set_style(square, "transform", &transform);
}

fn show(square: &HtmlElement) {
    set_style(square, "opacity", "1");
}

fn hide(square: &HtmlElement) {
    set_style(square, "opacity", "0");
}

fn share_within_margin() -> f64 {
    let share = js_sys::Math::random() * PLACE_ROOM;
    EDGE_MARGIN + share
}

/// The lit cells of a grid, where each rests, and whose turn it is to
/// move.
struct Trade {
    host: HtmlElement,
    squares: Vec<HtmlElement>,
    places: Vec<Place>,
    cell: f64,
    skew: Signal<f64>,
    turn: usize,
    timer: Option<Timer>,
}

type SharedTrade = Rc<RefCell<Trade>>;

type StoredTrade = StoredValue<Option<SharedTrade>, LocalStorage>;

fn free_place_of(trade: &Trade) -> Place {
    let mut place = Place::default();
    let skew = trade.skew.get_untracked();
    for _ in 0..PLACE_TRIES {
        let x = share_within_margin();
        let y = share_within_margin();
        let aim = Rest { x, y };
        let candidate = cell_at(&trade.host, aim, trade.cell, skew);
        let is_taken = trade.places.contains(&candidate);
        place = candidate;
        if !is_taken {
            return place;
        }
    }
    place
}

/// Puts each lit cell on its rest, and shows it.
fn settle(trade: &mut Trade) {
    let skew = trade.skew.get_untracked();
    trade.places.clear();
    for (square, rest) in trade.squares.iter().zip(RESTS) {
        let place = cell_at(&trade.host, rest, trade.cell, skew);
        trade.places.push(place);
        put(square, place, trade.cell);
        show(square);
    }
}

fn wait(trade: &SharedTrade, next: fn(&SharedTrade), delay_ms: u64) {
    let waiting = trade.clone();
    let timer = start_timeout(move || next(&waiting), delay_ms);
    trade.borrow_mut().timer = Some(timer);
}

/// The lit cell whose turn it is lands on a free cell; the next one waits
/// its rest.
fn land(trade: &SharedTrade) {
    let mut state = trade.borrow_mut();
    let turn = state.turn;
    let place = free_place_of(&state);
    if let Some(taken) = state.places.get_mut(turn) {
        *taken = place;
    }
    if let Some(square) = state.squares.get(turn) {
        put(square, place, state.cell);
        show(square);
    }
    let count = state.squares.len().max(1);
    state.turn = (turn + 1) % count;
    drop(state);
    wait(trade, leave, REST_MS);
}

/// The lit cell whose turn it is fades out, then lands elsewhere.
fn leave(trade: &SharedTrade) {
    let state = trade.borrow();
    let square = state.squares.get(state.turn);
    if let Some(square) = square {
        hide(square);
    }
    drop(state);
    wait(trade, land, FADE_MS);
}

/// Stops the trade where it is: every lit cell shows, and the fades in
/// flight land at once.
fn stop(trade: &SharedTrade) {
    let timer = trade.borrow_mut().timer.take();
    if let Some(timer) = timer {
        timer.clear();
    }
    let state = trade.borrow();
    for square in &state.squares {
        show(square);
    }
    land_transitions(&state.host);
}

fn follow_showing(trade: &SharedTrade, is_showing: bool) {
    if is_showing {
        wait(trade, leave, REST_MS);
        return;
    }
    stop(trade);
}

fn end_trade(trading: StoredTrade) {
    let ended = trading.try_update_value(Option::take).flatten();
    let Some(ended) = ended else {
        return;
    };
    stop(&ended);
}

fn squares_of(host: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(lit) = host.query_selector_all("[data-lit]") else {
        return Vec::new();
    };
    let mut squares = Vec::new();
    for index in 0..lit.length() {
        let node = lit.item(index);
        let square = node.and_then(|node| node.dyn_into::<HtmlElement>().ok());
        if let Some(square) = square {
            squares.push(square);
        }
    }
    squares
}

const DEMO_SKEW: f64 = -14.0;

fn skew_of(is_leaning: bool) -> f64 {
    if is_leaning {
        return DEMO_SKEW;
    }
    0.0
}

fn label_of(is_leaning: bool) -> &'static str {
    if is_leaning {
        return "Level the grid";
    }
    "Tilt the grid"
}

/// A faded grid that tilts and levels on a press, where four lit cells
/// trade places.
#[component]
pub fn Background07() -> impl IntoView {
    let is_leaning = RwSignal::new(false);
    let label = Signal::derive(move || label_of(is_leaning.get()).to_string());
    let skew = Signal::derive(move || skew_of(is_leaning.get()));
    view! {
        <DemoBand
            title="A grid where four cells trade places"
            background=move || view! { <GridPattern skew=skew fade=true /> }
        >
            <Button on_click=move |_| is_leaning.update(|leaning| *leaning = !*leaning)>
                <Swap swap_key=label>{move || label.get()}</Swap>
            </Button>
        </DemoBand>
    }
}

/// A grid of hairlines, plain or dashed, that can lean, where four lit
/// cells take turns to fade out and land on another cell. It fills its
/// parent, which must be positioned. Under reduced motion the lit cells
/// rest in place.
#[component]
fn GridPattern(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The lit cells wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// The side of a cell, in pixels.
    #[prop(default = DEFAULT_CELL)]
    size: f64,
    /// Dashed lines instead of solid ones.
    #[prop(optional)]
    dashed: bool,
    /// The lean of the grid, in degrees.
    #[prop(into, optional)]
    skew: Signal<f64>,
    /// Fades the grid out towards its edges.
    #[prop(optional)]
    fade: bool,
) -> impl IntoView {
    let pattern_id = use_id();
    let host = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell = MIN_CELL.max(size);
    let cells = use_cells(host, Signal::stored(cell));
    let inner = cell - 1.0;
    let is_showing = use_showing(host);
    let trading: StoredTrade = StoredValue::new_local(None);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let counted = cells.get();
        let reduce = should_reduce_motion.get();
        end_trade(trading);
        let Some(element) = host.get() else {
            return;
        };
        let has_columns = counted.columns > 0.0;
        let has_rows = counted.rows > 0.0;
        let has_cells = has_columns && has_rows;
        if !has_cells {
            return;
        }
        let host_element: HtmlElement = element.into();
        let squares = squares_of(&host_element);
        let mut trade = Trade {
            host: host_element,
            squares,
            places: Vec::new(),
            cell,
            skew,
            turn: 0,
            timer: None,
        };
        settle(&mut trade);
        if reduce {
            return;
        }
        let trade = Rc::new(RefCell::new(trade));
        let showing = is_showing.get_untracked();
        if showing {
            follow_showing(&trade, true);
        }
        trading.set_value(Some(trade));
    });
    Effect::new(move |previous: Option<bool>| {
        let showing = is_showing.get();
        let has_changed = previous.is_some_and(|previous| previous != showing);
        if !has_changed {
            return showing;
        }
        let trade = trading.with_value(Clone::clone);
        if let Some(trade) = trade {
            follow_showing(&trade, showing);
        }
        showing
    });
    on_cleanup(move || end_trade(trading));
    let host_class = move || {
        let mask = if_fade(fade);
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, mask, &caller_class])
    };
    let host_style = move || format!("color:{}", hue.get());
    let lean_style = move || format!("transform:skewX({}deg)", skew.get());
    let fill = format!("url(#{pattern_id})");
    let line = format!("M{cell} 0H0V{cell}");
    let squares = RESTS
        .iter()
        .map(|_| view! { <div data-lit="" style=lit_style_of(inner) class=LIT_CELL /> })
        .collect_view();
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            <div
                style=lean_style
                class="absolute -inset-x-1/2 inset-y-0 transition-transform duration-500 ease-(--ease-out-strong)"
            >
                <svg aria-hidden="true" class="absolute inset-0 size-full">
                    <defs>
                        <pattern
                            id=pattern_id
                            width=cell
                            height=cell
                            patternUnits="userSpaceOnUse"
                        >
                            <path
                                d=line
                                fill="none"
                                stroke="currentColor"
                                stroke-dasharray=dashes_of(dashed, cell)
                                shape-rendering="crispEdges"
                                style=LINE_STYLE
                                class="text-border"
                            />
                        </pattern>
                    </defs>
                    <rect width="100%" height="100%" fill=fill />
                </svg>
                {squares}
            </div>
        </div>
    }
}

fn if_fade(fade: bool) -> &'static str {
    if fade {
        return FADE_MASK;
    }
    ""
}
