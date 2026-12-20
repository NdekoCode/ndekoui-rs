use std::cell::Cell;
use std::rc::Rc;

use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{
    Element, EventTarget, HtmlElement, MediaQueryList, PointerEvent, ResizeObserver,
};
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::FileTextIcon;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::follower::{Follower, FollowerOptions, create_follower};
use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

/// What the pointer is drawn as inside a `CursorArea`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorMode {
    Name,
    Label,
    Crosshair,
}

#[derive(Clone, Debug, PartialEq)]
struct Presence {
    /// The cursor is inside the area.
    is_inside: bool,
    /// The word a target under the cursor gives with `data-cursor-label`.
    label: Option<String>,
    /// The cursor is over a field, or over an element that asks for the
    /// cursor of the system.
    is_native: bool,
}

#[derive(Clone)]
struct CursorParts {
    point: HtmlElement,
    column: HtmlElement,
    row: HtmlElement,
    across: HtmlElement,
    down: HtmlElement,
}

/// What a demonstration asks of a `CursorArea`.
#[derive(Clone, Copy)]
enum CursorRequest {
    GlideTo { across: f64, down: f64 },
    Leave,
}

/// The follower that draws the cursor, and the watch on the area's size.
struct CursorRig {
    follower: Follower,
    observer: Option<ResizeObserver>,
    _on_resize: Closure<dyn FnMut()>,
}

type StoredRig = StoredValue<Option<CursorRig>, LocalStorage>;

type StoredTimer = StoredValue<Option<Timer>, LocalStorage>;

const FINE_POINTER_QUERY: &str = "(pointer: fine)";

const NATIVE_CURSOR_TARGETS: &str = "input, textarea, select, [contenteditable=\"\"], [contenteditable=\"true\"], [data-cursor=\"native\"]";

const LABELLED_TARGET: &str = "[data-cursor-label]";

const LABEL_ATTRIBUTE: &str = "data-cursor-label";

/// A pointer is trailed by a light spring, a demonstration glides from
/// place to place.
const POINTER_STIFFNESS: f64 = 650.0;

const DEMO_STIFFNESS: f64 = 70.0;

const PRECISION_PX: f64 = 0.2;

/// A gliding cursor is close enough to its place this long after it set
/// off to tell what it is over.
const ARRIVAL_MS: u64 = 420;

/// Near the right or the bottom edge, the name and the figures move to the
/// other side of the cursor so the edge does not cut them.
const FLIP_ACROSS_PX: f64 = 128.0;

const FLIP_DOWN_PX: f64 = 44.0;

/// The tip of the arrow sits on the point of the cursor.
const ARROW_PATH: &str = "M0 0v15.2l4-3.9 2.6 5.9 2.7-1.2-2.6-5.8h5.6Z";

const TOUCH: &str = "touch";

const DEFAULT_COLOR: &str = "var(--primary)";

const AREA: &str =
    "relative isolate data-[cursor=drawn]:cursor-none data-[cursor=drawn]:**:cursor-none";

/// No text at all for an empty one: Leptos writes an empty text as a space
/// on the server, React writes nothing.
fn text_or_nothing(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

fn away() -> Presence {
    Presence {
        is_inside: false,
        label: None,
        is_native: false,
    }
}

fn inside() -> Presence {
    Presence {
        is_inside: true,
        label: None,
        is_native: false,
    }
}

/// Whether the main pointer of the device aims finely, as a mouse or a
/// trackpad does. It is false on the server and in the first render, as
/// reduced motion is.
fn use_fine_pointer() -> Signal<bool> {
    let is_fine = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<(MediaQueryList, Closure<dyn FnMut()>)>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let query = window().match_media(FINE_POINTER_QUERY);
        let Ok(Some(media)) = query else {
            return;
        };
        is_fine.set(media.matches());
        let read = media.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            let matches = read.matches();
            is_fine.set(matches);
        });
        let callback = on_change.as_ref().unchecked_ref();
        let _ = media.add_event_listener_with_callback("change", callback);
        watch.set_value(Some((media, on_change)));
    });
    on_cleanup(move || {
        let watched = watch.try_update_value(Option::take).flatten();
        let Some((media, on_change)) = watched else {
            return;
        };
        let callback = on_change.as_ref().unchecked_ref();
        let _ = media.remove_event_listener_with_callback("change", callback);
    });
    is_fine.into()
}

fn label_of(target: &Element, area: &Element) -> Option<String> {
    let labelled = target.closest(LABELLED_TARGET).ok().flatten()?;
    let is_in_area = area.contains(Some(&labelled));
    if !is_in_area {
        return None;
    }
    labelled.get_attribute(LABEL_ATTRIBUTE)
}

fn is_over_native_target(target: &Element, area: &Element) -> bool {
    let native = target.closest(NATIVE_CURSOR_TARGETS).ok().flatten();
    let Some(native) = native else {
        return false;
    };
    area.contains(Some(&native))
}

fn presence_of(target: Option<EventTarget>, area: &Element) -> Presence {
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return inside();
    };
    let is_in_area = area.contains(Some(&element));
    if !is_in_area {
        return away();
    }
    let label = label_of(&element, area);
    let is_native = is_over_native_target(&element, area);
    Presence {
        is_inside: true,
        label,
        is_native,
    }
}

/// What lies under a point of the area. The drawn cursor lets every
/// pointer through, so it is never the answer.
fn presence_at(area: &Element, x: f64, y: f64) -> Presence {
    let bounds = area.get_bounding_client_rect();
    let page_x = (bounds.left() + x) as f32;
    let page_y = (bounds.top() + y) as f32;
    let found = document().element_from_point(page_x, page_y);
    let target = found.map(EventTarget::from);
    presence_of(target, area)
}

fn set_transform(element: &HtmlElement, transform: &str) {
    let style = element.style();
    let _ = style.set_property("transform", transform);
}

fn write_figure(element: &HtmlElement, value: f64) {
    let rounded = (value + 0.5).floor() as i64;
    let text = rounded.to_string();
    let shown = element.text_content().unwrap_or_default();
    if shown != text {
        element.set_text_content(Some(&text));
    }
}

fn write_flag(element: &HtmlElement, name: &str, is_on: bool) {
    let value = is_on.to_string();
    let shown = element.get_attribute(name);
    let is_same = shown.as_deref() == Some(value.as_str());
    if !is_same {
        let _ = element.set_attribute(name, &value);
    }
}

fn draw_cursor(parts: &CursorParts, values: &[f64], width: f64, height: f64) {
    let x = values[0];
    let y = values[1];
    let left = hundredths_of(x);
    let top = hundredths_of(y);
    let point = format!("translate3d({left}px, {top}px, 0)");
    set_transform(&parts.point, &point);
    let column = format!("translate3d({left}px, 0, 0)");
    set_transform(&parts.column, &column);
    let row = format!("translate3d(0, {top}px, 0)");
    set_transform(&parts.row, &row);
    write_figure(&parts.across, x);
    write_figure(&parts.down, y);
    let is_near_right = x > width - FLIP_ACROSS_PX;
    let is_near_bottom = y > height - FLIP_DOWN_PX;
    write_flag(&parts.point, "data-flip-across", is_near_right);
    write_flag(&parts.point, "data-flip-down", is_near_bottom);
}

fn cursor_kind_of(follows_pointer: bool, presence: &Presence) -> &'static str {
    let is_drawn = presence.is_inside && !presence.is_native;
    if follows_pointer && is_drawn {
        return "drawn";
    }
    "system"
}

fn dot_state_of(is_shown: bool, has_label: bool) -> &'static str {
    if !is_shown {
        return "hidden";
    }
    if has_label {
        return "grown";
    }
    "shown"
}

fn clear_timer(timer: StoredTimer) {
    let running = timer.try_update_value(Option::take).flatten();
    if let Some(running) = running {
        running.clear();
    }
}

fn stop_rig(rig: StoredRig) {
    let ended = rig.try_update_value(Option::take).flatten();
    let Some(ended) = ended else {
        return;
    };
    ended.follower.stop();
    if let Some(observer) = ended.observer {
        observer.disconnect();
    }
}

/// Starts the follower that draws the cursor's parts, and keeps the area's
/// size for the flips.
fn rig_of(area: HtmlElement, parts: CursorParts) -> CursorRig {
    let width = f64::from(area.client_width());
    let height = f64::from(area.client_height());
    let size = Rc::new(Cell::new((width, height)));
    let measured = size.clone();
    let measured_area = area.clone();
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        let width = f64::from(measured_area.client_width());
        let height = f64::from(measured_area.client_height());
        measured.set((width, height));
    });
    let observer = ResizeObserver::new(on_resize.as_ref().unchecked_ref()).ok();
    if let Some(observer) = &observer {
        observer.observe(&area);
    }
    let options = FollowerOptions {
        stiffness: POINTER_STIFFNESS,
        precision: PRECISION_PX,
    };
    let follower = create_follower(
        2,
        move |values| {
            let (width, height) = size.get();
            draw_cursor(&parts, values, width, height);
        },
        options,
    );
    CursorRig {
        follower,
        observer,
        _on_resize: on_resize,
    }
}

/// Moves the drawn cursor of a `CursorArea` from outside, for a
/// demonstration: make one with `new` and hand it to the area's `handle`.
#[derive(Clone, Copy)]
struct CursorAreaHandle {
    request: RwSignal<Option<CursorRequest>>,
}

impl CursorAreaHandle {
    fn new() -> Self {
        let request = RwSignal::new(None);
        Self { request }
    }

    /// Glides the drawn cursor to a place of the area, in shares of its
    /// width and height.
    fn glide_to(&self, across: f64, down: f64) {
        let asked = CursorRequest::GlideTo { across, down };
        self.request.set(Some(asked));
    }

    /// Hides the drawn cursor, as a pointer that left the area.
    fn leave(&self) {
        self.request.set(Some(CursorRequest::Leave));
    }
}

/// A board two people share, where a colleague's cursor is drawn with
/// their name, as a word over what it can press, or as a crosshair with
/// its coordinates.
#[component]
pub fn Effect03() -> impl IntoView {
    let mode = RwSignal::new(CursorMode::Name);
    let selected_id = RwSignal::new(None::<&'static str>);
    let area = CursorAreaHandle::new();
    let is_still = use_prefers_reduced_motion();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let play_beat = move |beat: DemoBeat| {
        if let DemoBeat::Mode(next) = beat {
            mode.set(next);
            return;
        }
        if let DemoBeat::Glide(place) = beat {
            area.glide_to(place.across, place.down);
            return;
        }
        area.leave();
    };
    let mut steps = Vec::new();
    for round_mode in ROUND_MODES {
        for (after, beat) in round_of(round_mode) {
            let step = AutoplayStep::new(after, move || play_beat(beat));
            steps.push(step);
        }
    }
    let options = AutoplayOptions::new()
        .loop_after(900.0)
        .on_reset(move || area.leave())
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let leaves_demo_cursor = Memo::new(move |_| {
        let autoplaying = is_autoplaying.get();
        let hovered = is_hovered.get();
        let still = is_still.get();
        let is_demo_stopped = !autoplaying && !hovered;
        is_demo_stopped && !still
    });
    // Once a person took over, the cursor the demonstration drew goes:
    // their own pointer draws it from now on.
    Effect::new(move |_| {
        let leaves = leaves_demo_cursor.get();
        if leaves {
            area.leave();
        }
    });
    Effect::new(move |_| {
        let still = is_still.get();
        if still {
            area.glide_to(STILL_AT.across, STILL_AT.down);
        }
    });
    let mode_value = Signal::derive(move || {
        let current = mode.get();
        mode_value_of(current).to_string()
    });
    let change_mode = Callback::new(move |value: String| {
        let chosen = mode_of(&value);
        mode.set(chosen);
    });
    let tiles = move || {
        TILES
            .into_iter()
            .map(|tile| {
                let is_selected = Signal::derive(move || selected_id.get() == Some(tile.id));
                let toggle = Callback::new(move |()| {
                    let current = selected_id.get_untracked();
                    let next = toggled_selection(current, tile.id);
                    selected_id.set(next);
                });
                view! { <BoardTileButton tile=tile is_selected=is_selected on_toggle=toggle /> }
            })
            .collect_view()
    };

    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[22rem] flex-col items-center gap-3">
            <div
                class="w-full"
                on:pointerenter=move |event| hover.starts(&event)
                on:pointerleave=move |_| hover.ends()
            >
                <CursorArea
                    handle=area
                    mode=mode
                    name="Ines Duarte"
                    color=series_color_of(SeriesSlot::Two)
                    class="bg-foreground/[0.04] rounded-xl"
                >
                    <div class="grid grid-cols-2 gap-2 p-2.5">
                        {tiles}
                        <Input
                            attr:aria-label="Comment on the board"
                            attr:placeholder="Leave a comment"
                            class="col-span-2"
                        />
                    </div>
                </CursorArea>
            </div>
            <Segments value=mode_value segments=mode_segments() on_value_change=change_mode label="Cursor" />
        </div>
    }
}

/// An area where the pointer is drawn: an arrow with a name, a dot that
/// grows into the word of a `data-cursor-label` target, or a crosshair with
/// its coordinates. It trails the pointer on a light spring. The system
/// cursor stays over fields and `data-cursor="native"`, and everywhere on
/// touch screens, coarse pointers and under reduced motion.
#[component]
fn CursorArea(
    #[prop(into)] mode: Signal<CursorMode>,
    /// Whose arrow it is, in the name mode. Their picture is drawn from the
    /// name.
    #[prop(into)]
    name: String,
    /// The colour of the arrow, such as the series colour of the person.
    #[prop(into, optional)]
    color: Option<String>,
    /// Moves the drawn cursor from outside, for a demonstration.
    #[prop(optional)]
    handle: Option<CursorAreaHandle>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let area = NodeRef::<Div>::new();
    let point = NodeRef::<Span>::new();
    let column = NodeRef::<Span>::new();
    let row = NodeRef::<Span>::new();
    let across = NodeRef::<Span>::new();
    let down = NodeRef::<Span>::new();
    let rig: StoredRig = StoredValue::new_local(None);
    let arrival: StoredTimer = StoredValue::new_local(None);
    let presence = RwSignal::new(away());
    let last_label = RwSignal::new(String::new());
    let is_still = use_prefers_reduced_motion();
    let is_fine_pointer = use_fine_pointer();
    let follows_pointer = Signal::derive(move || {
        let fine = is_fine_pointer.get();
        let still = is_still.get();
        fine && !still
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(area) = area.get() else {
            return;
        };
        let Some(point) = point.get() else {
            return;
        };
        let Some(column) = column.get() else {
            return;
        };
        let Some(row) = row.get() else {
            return;
        };
        let Some(across) = across.get() else {
            return;
        };
        let Some(down) = down.get() else {
            return;
        };
        let parts = CursorParts {
            point: point.into(),
            column: column.into(),
            row: row.into(),
            across: across.into(),
            down: down.into(),
        };
        stop_rig(rig);
        let started = rig_of(area.into(), parts);
        rig.set_value(Some(started));
    });
    on_cleanup(move || {
        stop_rig(rig);
        clear_timer(arrival);
    });
    let show = move |next: Presence| {
        if let Some(label) = &next.label {
            last_label.set(label.clone());
        }
        let current = presence.get_untracked();
        let is_same = current == next;
        if !is_same {
            presence.set(next);
        }
    };
    let move_to = move |x: f64, y: f64, stiffness: f64| {
        let is_inside = presence.with_untracked(|current| current.is_inside);
        rig.with_value(|running| {
            let Some(running) = running else {
                return;
            };
            if !is_inside {
                running.follower.place(&[x, y]);
                return;
            }
            running.follower.set_stiffness(stiffness);
            running.follower.follow(&[x, y]);
        });
    };
    let leave = move || {
        clear_timer(arrival);
        show(away());
    };
    let follow_pointer = move |event: PointerEvent| {
        let follows = follows_pointer.get_untracked();
        if !follows {
            return;
        }
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            leave();
            return;
        }
        clear_timer(arrival);
        let Some(element) = area.get_untracked() else {
            return;
        };
        let bounds = element.get_bounding_client_rect();
        let x = f64::from(event.client_x()) - bounds.left();
        let y = f64::from(event.client_y()) - bounds.top();
        move_to(x, y, POINTER_STIFFNESS);
        let next = presence_of(event.target(), &element);
        show(next);
    };
    let leave_with_pointer = move |_: PointerEvent| {
        let follows = follows_pointer.get_untracked();
        if follows {
            leave();
        }
    };
    let hide_under_finger = move |event: PointerEvent| {
        let follows = follows_pointer.get_untracked();
        let is_finger = event.pointer_type() == TOUCH;
        if follows && is_finger {
            leave();
        }
    };
    let glide_to = move |across_share: f64, down_share: f64| {
        let Some(element) = area.get_untracked() else {
            return;
        };
        clear_timer(arrival);
        let x = across_share * f64::from(element.client_width());
        let y = down_share * f64::from(element.client_height());
        let still = is_still.get_untracked();
        if still {
            rig.with_value(|running| {
                if let Some(running) = running {
                    running.follower.place(&[x, y]);
                }
            });
            let placed = presence_at(&element, x, y);
            show(placed);
            return;
        }
        move_to(x, y, DEMO_STIFFNESS);
        show(inside());
        let arrive = move || {
            let arrived = presence_at(&element, x, y);
            show(arrived);
        };
        let arrival_timer = start_timeout(arrive, ARRIVAL_MS);
        arrival.set_value(Some(arrival_timer));
    };
    if let Some(handle) = handle {
        Effect::new(move |_| {
            let Some(request) = handle.request.get() else {
                return;
            };
            let CursorRequest::GlideTo { across, down } = request else {
                leave();
                return;
            };
            glide_to(across, down);
        });
    }
    let is_shown = Memo::new(move |_| {
        presence.with(|current| {
            let is_inside = current.is_inside;
            is_inside && !current.is_native
        })
    });
    let has_label = Memo::new(move |_| presence.with(|current| current.label.is_some()));
    let shows_in = move |shown_mode: CursorMode| {
        let shown = is_shown.get();
        let is_mode = mode.get() == shown_mode;
        shown && is_mode
    };
    let shows_arrow = move || shows_in(CursorMode::Name).to_string();
    let shows_crosshair = move || shows_in(CursorMode::Crosshair).to_string();
    let dot_state = move || {
        let shows_dot = shows_in(CursorMode::Label);
        dot_state_of(shows_dot, has_label.get())
    };
    let shows_label = move || {
        let shows_dot = shows_in(CursorMode::Label);
        let labelled = has_label.get();
        let shows = shows_dot && labelled;
        shows.to_string()
    };
    let cursor_kind = move || {
        let follows = follows_pointer.get();
        presence.with(|current| cursor_kind_of(follows, current))
    };
    let ink = color.unwrap_or_else(|| DEFAULT_COLOR.to_string());
    let ink_style = format!("--cursor-ink:{ink}");
    let label_key = Signal::derive(move || last_label.get());
    let avatar_seed = name.clone();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[AREA, &caller_classes])
    };

    view! {
        <div
            node_ref=area
            data-cursor=cursor_kind
            on:pointermove=follow_pointer
            on:pointerleave=leave_with_pointer
            on:pointerdown=hide_under_finger
            class=classes
        >
            {children()}
            <div
                aria-hidden="true"
                style=ink_style
                class="pointer-events-none absolute inset-0 z-10 overflow-hidden rounded-[inherit]"
            >
                <span
                    node_ref=column
                    data-visible=shows_crosshair
                    class="bg-primary/45 absolute inset-y-0 left-0 w-px opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100"
                ></span>
                <span
                    node_ref=row
                    data-visible=shows_crosshair
                    class="bg-primary/45 absolute inset-x-0 top-0 h-px opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100"
                ></span>
                <span node_ref=point class="group/point absolute top-0 left-0">
                    <span
                        data-visible=shows_arrow
                        class="absolute top-0 left-0 opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100"
                    >
                        <svg
                            width="16"
                            height="21"
                            viewBox="-1 -1 16 21"
                            class="absolute -top-px -left-px"
                        >
                            <path
                                d=ARROW_PATH
                                fill="var(--cursor-ink)"
                                stroke="white"
                                stroke-width="1.25"
                                stroke-linejoin="round"
                            ></path>
                        </svg>
                        <span class="surface-raised absolute top-[18px] left-3 flex h-6 items-center gap-1.5 rounded-full ps-0.5 pe-2 text-xs font-medium whitespace-nowrap group-data-[flip-across=true]/point:-translate-x-[calc(100%+1.25rem)] group-data-[flip-down=true]/point:-translate-y-[calc(100%+1.375rem)]">
                            <Avatar seed=avatar_seed class="size-5" />
                            {name}
                        </span>
                    </span>
                    <span
                        data-dot=dot_state
                        class="bg-foreground absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-[dot=grown]:scale-[2.6] data-[dot=shown]:opacity-100"
                    ></span>
                    <span
                        data-visible=shows_label
                        class="bg-foreground text-background absolute flex h-7 -translate-x-1/2 -translate-y-1/2 scale-75 items-center rounded-full px-3 text-xs font-medium whitespace-nowrap opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-[visible=true]:scale-100 data-[visible=true]:opacity-100"
                    >
                        <Swap swap_key=label_key>{move || text_or_nothing(last_label.get())}</Swap>
                    </span>
                    <span
                        data-visible=shows_crosshair
                        class="bg-primary absolute size-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100"
                    ></span>
                    <span
                        data-visible=shows_crosshair
                        class="surface-raised absolute top-2.5 left-2.5 flex h-5 items-center gap-1 rounded-md px-1.5 text-[11px] whitespace-nowrap tabular-nums opacity-0 transition-opacity duration-150 group-data-[flip-across=true]/point:-translate-x-[calc(100%+1.25rem)] group-data-[flip-down=true]/point:-translate-y-[calc(100%+1.25rem)] data-[visible=true]:opacity-100"
                    >
                        <span class="text-muted-foreground">"x"</span>
                        <span node_ref=across class="min-w-[3ch] text-end"></span>
                        <span class="text-muted-foreground ms-1">"y"</span>
                        <span node_ref=down class="min-w-[3ch] text-end"></span>
                    </span>
                </span>
            </div>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BoardTile {
    id: &'static str,
    name: &'static str,
    /// The word the cursor grows into over the tile: what a click does.
    action: &'static str,
    picture: Option<&'static str>,
}

#[derive(Clone, Copy)]
struct Waypoint {
    across: f64,
    down: f64,
}

/// One beat of the demonstration: a change of mode, a glide to a place, or
/// the cursor leaving the area.
#[derive(Clone, Copy)]
enum DemoBeat {
    Mode(CursorMode),
    Glide(Waypoint),
    Leave,
}

const TILES: [BoardTile; 2] = [
    BoardTile {
        id: "moodboard",
        name: "Moodboard",
        action: "Select",
        picture: Some("/images/scenes/scene-06.svg"),
    },
    BoardTile {
        id: "brief",
        name: "Launch brief",
        action: "Select",
        picture: None,
    },
];

const ROUND_MODES: [CursorMode; 3] = [CursorMode::Name, CursorMode::Label, CursorMode::Crosshair];

const ENTRY: Waypoint = Waypoint {
    across: 0.12,
    down: 0.18,
};

const OVER_PICTURE: Waypoint = Waypoint {
    across: 0.28,
    down: 0.38,
};

const OVER_BRIEF: Waypoint = Waypoint {
    across: 0.73,
    down: 0.3,
};

const OVER_FIELD: Waypoint = Waypoint {
    across: 0.42,
    down: 0.87,
};

const ON_THE_WAY_OUT: Waypoint = Waypoint {
    across: 0.62,
    down: 0.62,
};

/// Where the arrow rests under reduced motion: over the brief, as a
/// colleague looking at it.
const STILL_AT: Waypoint = Waypoint {
    across: 0.66,
    down: 0.34,
};

/// The same path in each mode: in from the corner, over the picture, over
/// the brief, over the field, and out.
fn round_of(mode: CursorMode) -> [(f64, DemoBeat); 7] {
    [
        (700.0, DemoBeat::Mode(mode)),
        (300.0, DemoBeat::Glide(ENTRY)),
        (900.0, DemoBeat::Glide(OVER_PICTURE)),
        (1300.0, DemoBeat::Glide(OVER_BRIEF)),
        (1300.0, DemoBeat::Glide(OVER_FIELD)),
        (1300.0, DemoBeat::Glide(ON_THE_WAY_OUT)),
        (1100.0, DemoBeat::Leave),
    ]
}

fn mode_value_of(mode: CursorMode) -> &'static str {
    if mode == CursorMode::Label {
        return "label";
    }
    if mode == CursorMode::Crosshair {
        return "crosshair";
    }
    "name"
}

fn mode_of(value: &str) -> CursorMode {
    if value == "label" {
        return CursorMode::Label;
    }
    if value == "crosshair" {
        return CursorMode::Crosshair;
    }
    CursorMode::Name
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("name", "Name"),
        Segment::new("label", "Label"),
        Segment::new("crosshair", "Crosshair"),
    ]
}

fn toggled_selection(current: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if current == Some(id) {
        return None;
    }
    Some(id)
}

/// The face of a tile: its picture, or a document mark.
#[component]
fn TileFace(tile: BoardTile) -> impl IntoView {
    let Some(picture) = tile.picture else {
        return view! {
            <span
                aria-hidden="true"
                class="bg-muted text-muted-foreground flex aspect-[4/3] items-center justify-center rounded-md"
            >
                <FileTextIcon class="size-5" />
            </span>
        }
        .into_any();
    };
    let style = format!("background-image:url({picture})");
    view! {
        <span aria-hidden="true" style=style class="block aspect-[4/3] rounded-md bg-cover bg-center"></span>
    }
    .into_any()
}

/// A tile of the board, pressed while it is selected.
#[component]
fn BoardTileButton(
    tile: BoardTile,
    #[prop(into)] is_selected: Signal<bool>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let pressed = move || is_selected.get().to_string();
    view! {
        <button
            type="button"
            aria-pressed=pressed
            data-cursor-label=tile.action
            on:click=move |_| on_toggle.run(())
            class="bg-card hairline-ring ring-border aria-pressed:ring-primary focus-visible:ring-ring focus-visible:ring-offset-background flex min-w-0 cursor-pointer flex-col gap-1.5 rounded-lg p-1.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-[0.97] aria-pressed:ring-[1.5px]"
        >
            <TileFace tile=tile />
            <span class="truncate px-0.5 text-xs font-medium">{tile.name}</span>
        </button>
    }
}
