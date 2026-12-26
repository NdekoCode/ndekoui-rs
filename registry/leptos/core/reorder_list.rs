use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_leptos::motion::{
    BothNodes, DragArea, DragAxis, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo,
    Point, ReorderKeyAction, ReorderKeyPress, Transition, reorder_key_action, use_drag,
    use_layout_slide,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SETTLE: Transition = Transition::spring(0.3, 0.0);

const DRAG_ELASTIC: f64 = 0.08;

const LIFTED: &str = "scale(1.02)";

const AT_REST: &str = "none";

const IS_RIGHT_TO_LEFT: bool = false;

const LIST: &str = "flex flex-col gap-2";

const ROW: &str = "relative flex items-center gap-1 rounded-xl bg-card p-1.5 text-card-foreground hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

const HANDLE: &str = "grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-md text-muted-foreground transition-colors hover:bg-foreground/5 hover:text-foreground active:cursor-grabbing";

const HINT: &str = "Drag the handle, use the move buttons, or press Space to pick up the row, the arrow keys to move it and Space to drop it.";

fn move_item<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut next = items.to_vec();
    let moved = next.remove(from);
    next.insert(to, moved);
    next
}

fn lift_of(is_held: bool, reduces_motion: bool) -> &'static str {
    let is_lifted = is_held && !reduces_motion;
    if is_lifted {
        return LIFTED;
    }
    AT_REST
}

fn lift_settle_of(has_lifted: bool) -> Option<String> {
    has_lifted.then(|| SETTLE.css_timing().transition("transform"))
}

fn z_index_of(offset: Point) -> &'static str {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return "1";
    }
    "unset"
}

fn tab_index_of(is_tab_stop: bool) -> &'static str {
    if is_tab_stop {
        return "0";
    }
    "-1"
}

fn row_of(event: &ev::KeyboardEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

fn sibling_of(row: &HtmlElement, is_before: bool) -> Option<Element> {
    if is_before {
        return row.previous_element_sibling();
    }
    row.next_element_sibling()
}

fn focus_neighbour(row: &HtmlElement, index: usize, target: usize) {
    let is_before = target < index;
    let neighbour = sibling_of(row, is_before);
    let neighbour = neighbour.and_then(|row| row.dyn_into::<HtmlElement>().ok());
    if let Some(neighbour) = neighbour {
        let _ = neighbour.focus();
    }
}

fn keep_focus(is_moving: StoredValue<bool>) {
    let focused = document().active_element();
    is_moving.set_value(true);
    request_animation_frame(move || {
        let focused = focused.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        if let Some(focused) = focused {
            let _ = focused.focus();
        }
        let _ = is_moving.try_set_value(false);
    });
}

#[derive(Clone, Copy)]
struct ListContext {
    keys: Memo<Vec<String>>,
    active: RwSignal<Option<String>>,
    tab_stop: Memo<Option<String>>,
    area: DragArea,
    is_moving: StoredValue<bool>,
    on_move: Callback<(usize, usize)>,
    on_reorder: Callback<(usize, usize)>,
    on_press: Callback<()>,
    on_drag_end: Callback<PanInfo>,
}

#[component]
fn ReorderRow(
    list: ListContext,
    item_key: String,
    #[prop(into)] label: Signal<String>,
    hint_id: String,
    children: Children,
) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let own_key = StoredValue::new(item_key);
    let index = Memo::new(move |last: Option<&usize>| {
        let key = own_key.get_value();
        let found = list
            .keys
            .with(|keys| keys.iter().position(|listed| *listed == key));
        found.or(last.copied()).unwrap_or_default()
    });
    let count = Memo::new(move |_| list.keys.with(Vec::len));
    let is_first = Signal::derive(move || index.get() == 0);
    let is_last = Signal::derive(move || index.get() + 1 == count.get());
    let grabbed_at = RwSignal::new(None::<usize>);
    let has_lifted = RwSignal::new(false);
    let lift = Callback::new(move |_: PanInfo| has_lifted.set(true));
    let drag = use_drag(DragOptions {
        limits: DragLimits::Inside(list.area),
        elastic: DragElastic::Uniform(DRAG_ELASTIC),
        snaps_to_origin: true,
        listens: false,
        on_start: Some(lift),
        on_end: Some(list.on_drag_end),
        reorders: true,
        on_reorder: Some(list.on_reorder),
        ..DragOptions::new(Some(DragDirection::Y))
    });
    let start_drag = move |event: ev::PointerEvent| {
        list.on_press.run(());
        drag.start(&event);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let is_on_row = event.target() == event.current_target();
        if !is_on_row {
            return;
        }
        let Some(row) = row_of(&event) else {
            return;
        };
        let key = event.key();
        let is_alt = event.alt_key();
        let is_control = event.ctrl_key();
        let is_meta = event.meta_key();
        let has_modifier = is_alt || is_control || is_meta;
        let grabbed = grabbed_at.get_untracked();
        let press = ReorderKeyPress {
            key: &key,
            has_modifier,
            is_repeat: event.repeat(),
            is_grabbed: grabbed.is_some(),
            is_right_to_left: IS_RIGHT_TO_LEFT,
        };
        let at = index.get_untracked();
        let action = reorder_key_action(press, DragAxis::Y, at, count.get_untracked());
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => {
                has_lifted.set(true);
                grabbed_at.set(Some(at));
            }
            ReorderKeyAction::Drop => grabbed_at.set(None),
            ReorderKeyAction::Restore => {
                grabbed_at.set(None);
                let from = grabbed.unwrap_or(at);
                let has_moved = from != at;
                if has_moved {
                    list.on_reorder.run((at, from));
                }
            }
            ReorderKeyAction::Move(target) => list.on_reorder.run((at, target)),
            ReorderKeyAction::Focus(target) => focus_neighbour(&row, at, target),
        }
        event.prevent_default();
    };
    let leave = move |_: ev::FocusEvent| {
        let is_moving = list.is_moving.get_value();
        if !is_moving {
            grabbed_at.set(None);
        }
    };
    let move_up = move |_: ev::MouseEvent| {
        let at = index.get_untracked();
        list.on_move.run((at, at - 1));
    };
    let move_down = move |_: ev::MouseEvent| {
        let at = index.get_untracked();
        list.on_move.run((at, at + 1));
    };
    let tab_index = move || {
        let key = own_key.get_value();
        let is_tab_stop = list.tab_stop.with(|stop| stop.as_ref() == Some(&key));
        tab_index_of(is_tab_stop)
    };
    let transform = move || {
        let is_grabbed = grabbed_at.get().is_some();
        let is_held = drag.is_dragging() || is_grabbed;
        lift_of(is_held, reduces_motion.get())
    };
    let up_label = move || format!("Move {} up", label.get());
    let down_label = move || format!("Move {} down", label.get());
    view! {
        <li
            node_ref=drag.node()
            class=ROW
            style:z-index=move || z_index_of(drag.offset())
            style:transform=transform
            style:transition=move || lift_settle_of(has_lifted.get())
            tabindex=tab_index
            aria-describedby=hint_id
            on:keydown=press_key
            on:focusin=move |_| list.active.set(Some(own_key.get_value()))
            on:focusout=leave
        >
            <span aria-hidden="true" class=HANDLE on:pointerdown=start_drag>
                <GripVerticalIcon class="size-4" />
            </span>
            <div class="min-w-0 flex-1 px-1">{children()}</div>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground"
                attr:aria-label=up_label
                disabled=is_first
                focusable_when_disabled=true
                on_click=move_up
            >
                <ChevronUpIcon />
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground"
                attr:aria-label=down_label
                disabled=is_last
                focusable_when_disabled=true
                on_click=move_down
            >
                <ChevronDownIcon />
            </Button>
        </li>
    }
}

#[component]
pub fn ReorderList<T>(
    #[prop(into)] items: Signal<Vec<T>>,
    #[prop(into)] on_reorder: Callback<Vec<T>>,
    #[prop(into)] get_key: Callback<T, String>,
    #[prop(into)] get_label: Callback<T, String>,
    #[prop(into)] render_item: Callback<T, AnyView>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let reduces_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let area = DragArea::new();
    let announcement = RwSignal::new(String::new());
    let is_pointer_dragging = StoredValue::new(false);
    let dragged_key = StoredValue::new(None::<String>);
    let is_moving = StoredValue::new(false);
    let active = RwSignal::new(None::<String>);
    let hint_id = use_id();
    let described_by = StoredValue::new(hint_id.clone());
    let keys = Memo::new(move |_| {
        let listed = items.get();
        listed
            .into_iter()
            .map(|item| get_key.run(item))
            .collect::<Vec<String>>()
    });
    let tab_stop = Memo::new(move |_| {
        let focused = active.get();
        keys.with(|keys| {
            let listed = focused.filter(|key| keys.contains(key));
            listed.or_else(|| keys.first().cloned())
        })
    });
    let announce = move |item: T, index: usize, count: usize| {
        let label = get_label.run(item);
        let position = index + 1;
        announcement.set(format!("{label} moved to position {position} of {count}"));
    };
    let change_order = move |from: usize, to: usize| {
        let current = items.get_untracked();
        let next = move_item(&current, from, to);
        slide.slide_on_change(SETTLE, reduces_motion.get_untracked());
        keep_focus(is_moving);
        on_reorder.run(next);
        current
    };
    let on_move = Callback::new(move |(from, to): (usize, usize)| {
        let before = change_order(from, to);
        announce(before[from].clone(), to, before.len());
    });
    let on_list_reorder = Callback::new(move |(from, to): (usize, usize)| {
        let before = change_order(from, to);
        let moved = before[from].clone();
        let key = get_key.run(moved.clone());
        dragged_key.set_value(Some(key));
        let is_dragging = is_pointer_dragging.get_value();
        if !is_dragging {
            announce(moved, to, before.len());
        }
    });
    let on_press = Callback::new(move |()| {
        is_pointer_dragging.set_value(true);
        dragged_key.set_value(None);
    });
    let on_drag_end = Callback::new(move |_: PanInfo| {
        is_pointer_dragging.set_value(false);
        let Some(moved) = dragged_key.get_value() else {
            return;
        };
        let current = items.get_untracked();
        let index = keys.with_untracked(|keys| keys.iter().position(|key| *key == moved));
        if let Some(index) = index {
            announce(current[index].clone(), index, current.len());
        }
    });
    let list = ListContext {
        keys,
        active,
        tab_stop,
        area,
        is_moving,
        on_move,
        on_reorder: on_list_reorder,
        on_press,
        on_drag_end,
    };
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[LIST, &caller_class])
    };
    view! {
        <ul
            node_ref=BothNodes(slide.node(), area.node())
            aria-label=move || aria_label.get()
            class=classes
            style="overflow-anchor:none"
        >
            <For
                each=move || items.get()
                key=move |item| get_key.run(item.clone())
                children=move |first| {
                    let key = get_key.run(first.clone());
                    let own_key = key.clone();
                    let item = Memo::new(move |_| {
                        let listed = items.get();
                        let found = listed.into_iter().find(|item| {
                            get_key.run(item.clone()) == own_key
                        });
                        found.unwrap_or_else(|| first.clone())
                    });
                    let label = Signal::derive(move || get_label.run(item.get()));
                    view! {
                        <ReorderRow
                            list=list
                            item_key=key
                            label=label
                            hint_id=described_by.get_value()
                        >
                            {move || render_item.run(item.get())}
                        </ReorderRow>
                    }
                }
            />
        </ul>
        <p id=hint_id class="sr-only">
            {HINT}
        </p>
        <p aria-live="polite" class="sr-only">
            {move || announcement.get()}
        </p>
    }
}
