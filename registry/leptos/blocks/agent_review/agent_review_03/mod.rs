pub mod data;
pub mod document;
pub mod fields;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::svg::Path;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Element};
use ndekoui_leptos::icons::FileTextIcon;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{DOCUMENT_NAME, FIELDS, FieldId, field_of};
use self::document::{DocumentPage, PointHandlers};
use self::fields::{FieldList, JsonPanel, SchemaPanel};
use self::session::{
    ExtractAction, ExtractState, ExtractTab, LOOP_AFTER_MS, SAVE_MS, initial, is_reading_done,
    pending_count_of, reducer, resting, script,
};

const THREAD: &str = "stroke-primary opacity-0 transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

/// The thread's style once it is hidden.
const THREAD_HIDDEN: &str = "opacity: 0";

/// The thread's style at the start of its stroke, before it draws.
const THREAD_UNDRAWN: &str = "transition: none; stroke-dashoffset: 1; opacity: 1";

/// The thread's style once drawn: the stroke offset slides to 0.
const THREAD_DRAWN: &str = "stroke-dashoffset: 0; opacity: 1";

fn tab_segments() -> Vec<Segment> {
    vec![
        Segment::new("fields", "Fields"),
        Segment::new("json", "JSON"),
        Segment::new("schema", "Schema"),
    ]
}

fn page_segments() -> Vec<Segment> {
    vec![Segment::new("1", "Page 1"), Segment::new("2", "Page 2")]
}

fn save_labels() -> MorphLabels {
    MorphLabels::new("Accept all", "Saving", "Saved")
}

fn page_of(value: &str) -> u8 {
    if value == "2" {
        return 2;
    }
    1
}

fn tab_of(value: &str) -> ExtractTab {
    if value == "json" {
        return ExtractTab::Json;
    }
    if value == "schema" {
        return ExtractTab::Schema;
    }
    ExtractTab::Fields
}

fn status_of(state: &ExtractState) -> String {
    if state.save == MorphState::Done {
        return String::from("Saved to your records");
    }
    if !is_reading_done(state) {
        return format!("Reading page {}", state.page);
    }
    let pending = pending_count_of(state);
    if pending == 0 {
        return String::from("Every value is checked");
    }
    if pending == 1 {
        return String::from("1 value needs a look");
    }
    format!("{pending} values need a look")
}

fn active_of(
    hovered: Option<FieldId>,
    pointed: Option<FieldId>,
    is_autoplaying: bool,
) -> Option<FieldId> {
    if hovered.is_some() {
        return hovered;
    }
    if is_autoplaying {
        return pointed;
    }
    None
}

fn can_accept_of(state: &ExtractState) -> bool {
    let has_pending = pending_count_of(state) > 0;
    is_reading_done(state) && !has_pending
}

fn middle_of(rect: &DomRect) -> f64 {
    let half = rect.height() / 2.0;
    rect.top() + half
}

fn found_in(wrapper: &Element, selector: &str) -> Option<Element> {
    let found = wrapper.query_selector(selector);
    found.ok().flatten()
}

/// The curve from the value's box on the page to its row, in the wrapper's
/// frame. None when either is missing, or when the list sits under the page
/// instead of beside it.
fn curve_of(wrapper: &Element, active: Option<FieldId>) -> Option<String> {
    let key = active?.key();
    let box_selector = format!("[data-box='{key}']");
    let row_selector = format!("[data-row='{key}']");
    let value_box = found_in(wrapper, &box_selector)?;
    let row = found_in(wrapper, &row_selector)?;
    let frame = wrapper.get_bounding_client_rect();
    let from = value_box.get_bounding_client_rect();
    let to = row.get_bounding_client_rect();
    let start_x = from.right() - frame.left();
    let end_x = to.left() - frame.left();
    let is_side_by_side = end_x > start_x;
    if !is_side_by_side {
        return None;
    }
    let start_y = middle_of(&from) - frame.top();
    let end_y = middle_of(&to) - frame.top();
    let bend_x = (start_x + end_x) / 2.0;
    let curve =
        format!("M {start_x} {start_y} C {bend_x} {start_y}, {bend_x} {end_y}, {end_x} {end_y}");
    Some(curve)
}

/// The thread is written to the path directly: pointing at a value
/// re-renders nothing but the two things it lights. It draws from its
/// start each time it moves.
fn draw_thread(wrapper: &Element, path: &Element, active: Option<FieldId>) {
    let curve = curve_of(wrapper, active);
    let Some(curve) = curve else {
        let _ = path.set_attribute("style", THREAD_HIDDEN);
        return;
    };
    let _ = path.set_attribute("d", &curve);
    let _ = path.set_attribute("style", THREAD_UNDRAWN);
    // Reading the box lays the path out at the start of its stroke.
    let _ = path.get_bounding_client_rect();
    let _ = path.set_attribute("style", THREAD_DRAWN);
}

/// A purchase order read field by field: each value lights its box on the
/// page and its row in the list, a thread runs between them, the values
/// read with low confidence wait for a person, and Accept all saves them.
#[component]
pub fn AgentReview03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let hovered = RwSignal::new(None::<FieldId>);
    let wrapper_ref = NodeRef::<Div>::new();
    let path_ref = NodeRef::<Path>::new();
    let active_id = Signal::derive(move || {
        let pointed = state.with(|state| state.pointed);
        active_of(hovered.get(), pointed, is_autoplaying.get())
    });
    let layout = Memo::new(move |_| state.with(|state| (state.page, state.tab, state.shown)));
    // Effects run after the page has the render, and never on the server.
    Effect::new(move |_| {
        let active = active_id.get();
        layout.track();
        let Some(wrapper) = wrapper_ref.get() else {
            return;
        };
        let Some(path) = path_ref.get() else {
            return;
        };
        let wrapper: Element = wrapper.unchecked_into();
        let path: Element = path.unchecked_into();
        draw_thread(&wrapper, &path, active);
    });
    let status = Signal::derive(move || state.with(status_of));
    let message = Signal::derive(move || {
        let text = status.get();
        let message = spoken_unless(is_autoplaying.get(), &text);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let cannot_accept = Signal::derive(move || !state.with(can_accept_of));
    let accept_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("accept");
        pressed_solid_of(is_pressed).to_string()
    });
    let page = Signal::derive(move || state.with(|state| state.page));
    let page_value = Signal::derive(move || page.get().to_string());
    let tab = Signal::derive(move || state.with(|state| state.tab));
    let tab_value = Signal::derive(move || tab.get().value().to_string());
    let shown = Signal::derive(move || state.with(|state| state.shown));
    let save = Signal::derive(move || state.with(|state| state.save));
    let point = Callback::new(move |id: Option<FieldId>| hovered.set(id));
    let pick = Callback::new(move |id: FieldId| {
        let field = field_of(id);
        act.run(ExtractAction::Page(field.page));
        act.run(ExtractAction::Tab(ExtractTab::Fields));
    });
    let confirm = Callback::new(move |id: FieldId| act.run(ExtractAction::Confirmed(id)));
    let edit = Callback::new(move |(id, value): (FieldId, String)| {
        act.run(ExtractAction::Edited(id, value));
    });
    let change_page = Callback::new(move |value: String| {
        let page = page_of(&value);
        act.run(ExtractAction::Page(page));
    });
    let change_tab = Callback::new(move |value: String| {
        let tab = tab_of(&value);
        act.run(ExtractAction::Tab(tab));
    });
    let accept = move || {
        act.run(ExtractAction::Saving);
        let finish = move || act.run(ExtractAction::Saved);
        timeouts.schedule(finish, SAVE_MS);
    };
    let handlers = PointHandlers {
        active_id,
        shown,
        on_point: point,
        on_pick: pick,
    };
    let field_count = FIELDS.len();

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-4">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <span
                            aria-hidden="true"
                            class="keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md"
                        >
                            <FileTextIcon class="size-3.5" />
                        </span>
                        <div class="flex min-w-40 flex-1 flex-col leading-tight">
                            <h1 class="truncate font-mono text-[13px] font-medium">
                                {DOCUMENT_NAME}
                            </h1>
                            <Swap swap_key=status class="text-muted-foreground text-xs">
                                {move || status.get()}
                            </Swap>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Read it again"
                        />
                    </header>

                    <div
                        node_ref=wrapper_ref
                        class="relative flex flex-col gap-4 @3xl:flex-row @3xl:items-start @3xl:gap-10"
                    >
                        <section
                            aria-label="Document"
                            class="bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-3 rounded-xl p-3"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <Segments
                                    label="Page"
                                    value=page_value
                                    segments=page_segments()
                                    on_value_change=change_page
                                />
                                <span class="text-muted-foreground text-xs">"2 pages"</span>
                            </div>
                            <DocumentPage page=page handlers=handlers />
                        </section>

                        <section
                            aria-label="Extraction"
                            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-[22rem] @3xl:shrink-0"
                        >
                            <div class="flex items-center justify-between gap-2">
                                <Segments
                                    label="View"
                                    value=tab_value
                                    segments=tab_segments()
                                    on_value_change=change_tab
                                />
                                <span class="text-muted-foreground text-xs tabular-nums">
                                    {move || shown.get()}
                                    " of "
                                    {field_count}
                                </span>
                            </div>

                            <div class="min-h-[13rem]">
                                <Show when=move || tab.get() == ExtractTab::Fields>
                                    <FieldList
                                        state=state
                                        active_id=active_id
                                        pressed=pressed
                                        on_point=point
                                        on_pick=pick
                                        on_confirm=confirm
                                        on_edit=edit
                                    />
                                </Show>
                                <Show when=move || tab.get() == ExtractTab::Json>
                                    <JsonPanel state=state />
                                </Show>
                                <Show when=move || tab.get() == ExtractTab::Schema>
                                    <SchemaPanel />
                                </Show>
                            </div>

                            <div class="flex items-center justify-between gap-3">
                                <span class="text-muted-foreground text-xs">
                                    "Illustrative confidence"
                                </span>
                                <MorphButton
                                    r#type="button"
                                    size=ButtonSize::Sm
                                    state=save
                                    labels=save_labels()
                                    disabled=cannot_accept
                                    on_click=move |_| accept()
                                    class=accept_class
                                />
                            </div>
                        </section>

                        <svg
                            aria-hidden="true"
                            class="pointer-events-none absolute inset-0 hidden size-full overflow-visible @3xl:block"
                        >
                            <path
                                node_ref=path_ref
                                pathLength="1"
                                stroke-dasharray="1"
                                fill="none"
                                stroke-width="1.5"
                                stroke-linecap="round"
                                class=THREAD
                            ></path>
                        </svg>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
