pub mod data;
pub mod document;
pub mod fields;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::FileTextIcon;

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

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the key of the pointed field.
const ACTIVE_SLOT: &str = "__ACTIVE__";

/// The thread from a value on the page to its row, written to the path
/// directly: pointing at a value re-renders nothing but the two things it
/// lights. The wrapper is the parent of the Document section, the path the
/// one in its svg. A script measures them, since Dioxus desktop and mobile
/// run Rust outside the page.
const DRAW_THREAD: &str = r#"
const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
const wrapper = root?.querySelector('section[aria-label="Document"]')?.parentElement;
const path = wrapper?.querySelector(':scope > svg > path');
if (!wrapper || !path) {
  return;
}
const id = __ACTIVE__;
const box = wrapper.querySelector(`[data-box='${id}']`);
const row = wrapper.querySelector(`[data-row='${id}']`);
if (!box || !row) {
  path.style.opacity = '0';
  return;
}
const frame = wrapper.getBoundingClientRect();
const from = box.getBoundingClientRect();
const to = row.getBoundingClientRect();
const startX = from.right - frame.left;
const endX = to.left - frame.left;
if (endX <= startX) {
  path.style.opacity = '0';
  return;
}
const startY = from.top + from.height / 2 - frame.top;
const endY = to.top + to.height / 2 - frame.top;
const bendX = (startX + endX) / 2;
path.setAttribute('d', `M ${startX} ${startY} C ${bendX} ${startY}, ${bendX} ${endY}, ${endX} ${endY}`);
path.style.transition = 'none';
path.style.strokeDashoffset = '1';
path.style.opacity = '1';
path.getBoundingClientRect();
path.style.transition = '';
path.style.strokeDashoffset = '0';
"#;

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

/// The key the boxes and rows carry, or nothing any of them carries.
fn active_key_of(active: Option<FieldId>) -> &'static str {
    let Some(id) = active else {
        return "";
    };
    id.key()
}

fn draw_thread(mark: Option<String>, active: Option<FieldId>) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let key = active_key_of(active);
    let key = format!("{key:?}");
    let source = DRAW_THREAD.replace(MARK_SLOT, &mark);
    let source = source.replace(ACTIVE_SLOT, &key);
    let _ = dioxus::document::eval(&source);
}

/// A purchase order read field by field: each value lights its box on the
/// page and its row in the list, a thread runs between them, the values
/// read with low confidence wait for a person, and Accept all saves them.
#[component]
pub fn AgentReview03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let mut hovered = use_signal(|| None::<FieldId>);
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let active_id = active_of(hovered(), state.pointed, is_autoplaying);
    let layout = (state.page, state.tab, state.shown);
    // Effects run once the page has the render, and never on the server.
    let thread = use_reactive((&active_id, &layout), move |(active_id, _)| {
        draw_thread(session.mark(), active_id);
    });
    use_effect(thread);
    let point = use_callback(move |id: Option<FieldId>| hovered.set(id));
    let pick = use_callback(move |id: FieldId| {
        let field = field_of(id);
        session.act(ExtractAction::Page(field.page));
        session.act(ExtractAction::Tab(ExtractTab::Fields));
    });
    let status = status_of(&state);
    let message = spoken_unless(is_autoplaying, &status).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let can_accept = can_accept_of(&state);
    let is_accept_pressed = pressed == Some("accept");
    let accept_class = pressed_solid_of(is_accept_pressed);
    let page_value = state.page.to_string();
    let tab_value = state.tab.value();
    let change_page = move |value: String| {
        let page = page_of(&value);
        session.act(ExtractAction::Page(page));
    };
    let change_tab = move |value: String| {
        let tab = tab_of(&value);
        session.act(ExtractAction::Tab(tab));
    };
    let accept = move |_: MouseEvent| {
        session.act(ExtractAction::Saving);
        let finish = move || session.act(ExtractAction::Saved);
        timeouts.schedule(finish, SAVE_MS);
    };
    let handlers = PointHandlers {
        active_id,
        shown: state.shown,
        on_point: point,
        on_pick: pick,
    };
    let field_count = FIELDS.len();

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8",
                div { class: "mx-auto flex max-w-5xl flex-col gap-4",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        span {
                            "aria-hidden": "true",
                            class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
                            FileTextIcon { class: "size-3.5" }
                        }
                        div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                            h1 { class: "truncate font-mono text-[13px] font-medium",
                                {DOCUMENT_NAME}
                            }
                            Swap {
                                swap_key: status.clone(),
                                class: "text-muted-foreground text-xs",
                                "{status}"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Read it again",
                        }
                    }

                    div { class: "relative flex flex-col gap-4 @3xl:flex-row @3xl:items-start @3xl:gap-10",
                        section {
                            "aria-label": "Document",
                            class: "bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-3 rounded-xl p-3",
                            div { class: "flex items-center justify-between gap-2",
                                Segments {
                                    label: "Page",
                                    value: page_value,
                                    segments: page_segments(),
                                    on_value_change: change_page,
                                }
                                span { class: "text-muted-foreground text-xs", "2 pages" }
                            }
                            DocumentPage { page: state.page, handlers }
                        }

                        section {
                            "aria-label": "Extraction",
                            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-[22rem] @3xl:shrink-0",
                            div { class: "flex items-center justify-between gap-2",
                                Segments {
                                    label: "View",
                                    value: tab_value,
                                    segments: tab_segments(),
                                    on_value_change: change_tab,
                                }
                                span { class: "text-muted-foreground text-xs tabular-nums",
                                    "{state.shown} of {field_count}"
                                }
                            }

                            div { class: "min-h-[13rem]",
                                if state.tab == ExtractTab::Fields {
                                    FieldList {
                                        state: state.clone(),
                                        active_id,
                                        pressed,
                                        on_point: point,
                                        on_pick: pick,
                                        on_confirm: move |id: FieldId| session.act(ExtractAction::Confirmed(id)),
                                        on_edit: move |(id, value): (FieldId, String)| {
                                            session.act(ExtractAction::Edited(id, value));
                                        },
                                    }
                                }
                                if state.tab == ExtractTab::Json {
                                    JsonPanel { state: state.clone() }
                                }
                                if state.tab == ExtractTab::Schema {
                                    SchemaPanel {}
                                }
                            }

                            div { class: "flex items-center justify-between gap-3",
                                span { class: "text-muted-foreground text-xs", "Illustrative confidence" }
                                MorphButton {
                                    r#type: "button",
                                    size: ButtonSize::Sm,
                                    state: state.save,
                                    labels: save_labels(),
                                    disabled: !can_accept,
                                    onclick: accept,
                                    class: accept_class,
                                }
                            }
                        }

                        svg {
                            "aria-hidden": "true",
                            class: "pointer-events-none absolute inset-0 hidden size-full overflow-visible @3xl:block",
                            path {
                                "pathLength": "1",
                                "stroke-dasharray": "1",
                                "fill": "none",
                                "stroke-width": "1.5",
                                "stroke-linecap": "round",
                                class: THREAD,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
