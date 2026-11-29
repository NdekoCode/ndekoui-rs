//! One toast of a stack: it measures itself and slides in, keeps its place
//! as newer toasts arrive, closes after its time unless the stack is open,
//! follows a swipe and leaves.

use std::time::Duration;

use leptos::ev;
use leptos::html::Li;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::toast::{
    CLOSE_BUTTON_ARIA_LABEL, Swipe, SwipeAmount, SwipeDirections, SwipeEnd, SwipeOut,
    TIME_BEFORE_UNMOUNT_MS, ToastHeight, ToastId, ToastPlace, ToastPosition, ToastTimer, ToastType,
    add_height, closes_on_its_own, height_index, remove_height, set_height, toast_duration,
    toast_offset, toast_style,
};
use web_sys::{Element, HtmlElement, MouseEvent, PointerEvent};

use super::store::ToastRecord;
use super::toaster::{Stack, StackConfig, ToastEntry};
use super::{ToastAction, ToastClassNames, ToastContent, ToastIcon};
use crate::icons::XIcon;
use crate::time::now_ms;

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

fn entry_of(entries: &[ToastEntry], id: &ToastId) -> Option<ToastEntry> {
    let entry = entries.iter().find(|entry| &entry.record.id == id);
    entry.cloned()
}

fn index_of(entries: &[ToastEntry], id: &ToastId) -> usize {
    let index = entries.iter().position(|entry| &entry.record.id == id);
    index.unwrap_or_default()
}

/// How many toasts of the stack ask for the same position as this one.
fn count_of(entries: &[ToastEntry], position: Option<ToastPosition>) -> usize {
    let mut count = 0;
    for entry in entries {
        let is_same = entry.record.options.position == position;
        if is_same {
            count += 1;
        }
    }
    count
}

fn heights_of(heights: &[ToastHeight], position: Option<ToastPosition>) -> Vec<ToastHeight> {
    let mut kept = Vec::new();
    for height in heights {
        let is_same = height.position == position;
        if is_same {
            kept.push(height.clone());
        }
    }
    kept
}

/// The offset the style shows: the one saved as the toast left, once it
/// has.
fn shown_offset(is_removed: bool, offset_before_remove: f64, offset: f64) -> f64 {
    if is_removed {
        return offset_before_remove;
    }
    offset
}

/// Class names joined with spaces, the empty and missing ones left out.
fn join_classes(parts: &[Option<&str>]) -> String {
    let mut classes = Vec::new();
    for part in parts.iter().flatten() {
        let is_empty = part.is_empty();
        if !is_empty {
            classes.push(*part);
        }
    }
    classes.join(" ")
}

/// A part's class from the stack's class names and from the toast's own.
fn part_classes(
    config: &StackConfig,
    record: &ToastRecord,
    part: fn(&ToastClassNames) -> Option<&str>,
) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let stack_class = stack_names.and_then(part);
    let own_class = own_names.and_then(part);
    join_classes(&[stack_class, own_class])
}

fn toast_classes(config: &StackConfig, record: &ToastRecord) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let kind = record.kind;
    let parts = [
        config.defaults.class.as_deref(),
        record.options.class.as_deref(),
        stack_names.and_then(|names| names.toast.as_deref()),
        own_names.and_then(|names| names.toast.as_deref()),
        stack_names.and_then(|names| names.of_kind(kind)),
        own_names.and_then(|names| names.of_kind(kind)),
    ];
    join_classes(&parts)
}

fn description_classes(config: &StackConfig, record: &ToastRecord) -> String {
    let stack_names = config.defaults.class_names.as_ref();
    let own_names = record.options.class_names.as_ref();
    let parts = [
        config.defaults.description_class.as_deref(),
        record.options.description_class.as_deref(),
        stack_names.and_then(|names| names.description.as_deref()),
        own_names.and_then(|names| names.description.as_deref()),
    ];
    join_classes(&parts)
}

/// `data-invert`: the toast's own when on, else the stack's.
fn invert_of(own: Option<bool>, stack: Option<bool>) -> Option<bool> {
    let is_own_on = own == Some(true);
    if is_own_on {
        return own;
    }
    stack
}

/// The toast's height without the stack's crop.
fn natural_height(element: &HtmlElement) -> f64 {
    let style = element.style();
    let original = style.get_property_value("height").unwrap_or_default();
    let _ = style.set_property("height", "auto");
    let height = element.get_bounding_client_rect().height();
    let had_height = !original.is_empty();
    if had_height {
        let _ = style.set_property("height", &original);
    } else {
        let _ = style.remove_property("height");
    }
    height
}

fn page_has_selection() -> bool {
    let selection = window().get_selection();
    let Ok(Some(selection)) = selection else {
        return false;
    };
    let text = selection.to_string();
    text.length() > 0
}

fn event_element(event: &PointerEvent) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

fn is_button(element: Option<&Element>) -> bool {
    let Some(element) = element else {
        return false;
    };
    element.tag_name() == "BUTTON"
}

/// A close timer's delay: the browser's timer holds at most `i32::MAX`.
fn timeout_of(delay: f64) -> Duration {
    let longest = f64::from(i32::MAX);
    let clamped = delay.clamp(0.0, longest);
    Duration::from_millis(clamped as u64)
}

fn call_back(callback: Option<&super::ToastCallback>, id: &ToastId) {
    if let Some(callback) = callback {
        callback(id);
    }
}

fn clear_timeout(handle: StoredValue<Option<TimeoutHandle>>) {
    let handle = handle.try_update_value(Option::take).flatten();
    if let Some(handle) = handle {
        handle.clear();
    }
}

/// One toast of a stack: sonner's `Toast`.
#[component]
pub(super) fn ToastItem(
    stack: Stack,
    id: ToastId,
    position: ToastPosition,
    list: Memo<Vec<ToastEntry>>,
) -> impl IntoView {
    let node = NodeRef::<Li>::new();
    let first = list.with_untracked(|entries| entry_of(entries, &id));
    let Some(first) = first else {
        return ().into_any();
    };
    let first_record = first.record;
    let cleanup_id = id.clone();
    let toast_id = StoredValue::new(id);
    let record = Memo::new(move |_| {
        let entry = toast_id.with_value(|id| list.with(|entries| entry_of(entries, id)));
        let Some(entry) = entry else {
            return first_record.clone();
        };
        entry.record
    });
    let is_deleted = Memo::new(move |_| {
        let entry = toast_id.with_value(|id| list.with(|entries| entry_of(entries, id)));
        entry.is_some_and(|entry| entry.delete)
    });
    let index =
        Memo::new(move |_| toast_id.with_value(|id| list.with(|entries| index_of(entries, id))));
    let own_position = Memo::new(move |_| record.with(|record| record.options.position));
    let count = Memo::new(move |_| {
        let position = own_position.get();
        stack.filtered.with(|entries| count_of(entries, position))
    });
    let heights = Memo::new(move |_| {
        let position = own_position.get();
        stack.heights.with(|heights| heights_of(heights, position))
    });
    let gap = stack.config.with_value(|config| config.gap);
    let offset = Memo::new(move |_| {
        let height_index =
            toast_id.with_value(|id| heights.with(|heights| height_index(heights, id)));
        heights.with(|heights| toast_offset(heights, height_index, gap))
    });
    let duration = Memo::new(move |_| {
        let own = record.with(|record| record.options.duration);
        let stack_duration = stack.config.with_value(|config| config.duration);
        toast_duration(own, stack_duration)
    });
    let swipe_directions = stack.config.with_value(|config| config.swipe_directions);
    let swipe_directions =
        swipe_directions.unwrap_or_else(|| SwipeDirections::of_position(position));

    let mounted = RwSignal::new(false);
    let removed = RwSignal::new(false);
    let swipe = RwSignal::new(Swipe::default());
    let swipe_amount = RwSignal::new(None::<SwipeAmount>);
    // Its `data-swiped`, one task behind the swipe, as sonner renders it
    // after the browser has handled the move: turned on within the move,
    // its `user-select: none` makes WebKit select the toast's text sooner,
    // and the selection stops the swipe one move early.
    let shown_swiped = RwSignal::new(false);
    let offset_before_remove = RwSignal::new(0.0);
    let initial_height = RwSignal::new(0.0);
    let timer = StoredValue::new(ToastTimer::new(duration.get_untracked()));
    let close_timeout = StoredValue::new(None::<TimeoutHandle>);

    let is_dismissible =
        move || record.with_untracked(|record| record.options.dismissible != Some(false));
    let call_on_dismiss = move || {
        record.with_untracked(|record| call_back(record.options.on_dismiss.as_ref(), &record.id));
    };
    let delete_toast = move || {
        removed.set(true);
        offset_before_remove.set(offset.get_untracked());
        let id = toast_id.get_value();
        stack.heights.update(|heights| remove_height(heights, &id));
        let unmount_delay = Duration::from_millis(TIME_BEFORE_UNMOUNT_MS);
        let _ = set_timeout_with_handle(move || stack.remove_toast(&id), unmount_delay);
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let duration = duration.get();
        timer.update_value(|timer| timer.set_duration(duration));
    });
    // Measured before it slides in: measuring settles its hidden place, so
    // the slide plays from there.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let is_mounted = mounted.get_untracked();
        if is_mounted {
            return;
        }
        let height = element.get_bounding_client_rect().height();
        initial_height.set(height);
        let entry = ToastHeight {
            id: toast_id.get_value(),
            height,
            position: own_position.get_untracked(),
        };
        stack.heights.update(|heights| add_height(heights, entry));
        mounted.set(true);
    });
    on_cleanup(move || {
        let _ = stack
            .heights
            .try_update(|heights| remove_height(heights, &cleanup_id));
    });
    // Measured again when its content changes.
    Effect::new(move |_| {
        let is_mounted = mounted.get();
        record.track();
        if !is_mounted {
            return;
        }
        let Some(element) = node.get_untracked() else {
            return;
        };
        let height = natural_height(&element);
        initial_height.set(height);
        let entry = ToastHeight {
            id: toast_id.get_value(),
            height,
            position: own_position.get_untracked(),
        };
        stack.heights.update(|heights| set_height(heights, entry));
    });
    // The close timer, paused while the stack is open or pressed, or the
    // page hidden.
    Effect::new(move |_| {
        let is_expanded = stack.expanded.get();
        let is_interacting = stack.interacting.get();
        let is_page_shown = stack.is_page_shown.get();
        let (kind, own_duration) = record.with(|record| (record.kind, record.options.duration));
        clear_timeout(close_timeout);
        let closes = closes_on_its_own(kind, own_duration);
        if !closes {
            return;
        }
        let now = now_ms();
        let is_paused = is_expanded || is_interacting || !is_page_shown;
        if is_paused {
            timer.update_value(|timer| timer.pause(now));
            return;
        }
        let mut delay = None;
        timer.update_value(|timer| delay = timer.start(now));
        let Some(delay) = delay else {
            return;
        };
        let close = move || {
            record.with_untracked(|record| {
                call_back(record.options.on_auto_close.as_ref(), &record.id)
            });
            delete_toast();
        };
        let handle = set_timeout_with_handle(close, timeout_of(delay));
        close_timeout.set_value(handle.ok());
    });
    on_cleanup(move || clear_timeout(close_timeout));
    // Dismissed through `dismiss`.
    Effect::new(move |_| {
        let should_delete = is_deleted.get();
        let is_removed = removed.get_untracked();
        if !should_delete || is_removed {
            return;
        }
        delete_toast();
        call_on_dismiss();
    });

    let show_swiped = move || {
        let is_swiped = swipe.try_with_untracked(Swipe::is_swiped);
        if let Some(is_swiped) = is_swiped {
            shown_swiped.try_set(is_swiped);
        }
    };

    let on_pointer_down = move |event: PointerEvent| {
        let is_right_button = event.button() == 2;
        if is_right_button {
            return;
        }
        let is_loading = record.with_untracked(|record| record.kind == Some(ToastType::Loading));
        if is_loading || !is_dismissible() {
            return;
        }
        offset_before_remove.set(offset.get_untracked());
        let target = event_element(&event);
        if let Some(target) = &target {
            let _ = target.set_pointer_capture(event.pointer_id());
        }
        let on_button = is_button(target.as_ref());
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let now = now_ms();
        swipe.update(|swipe| swipe.press(x, y, now, on_button));
    };
    let on_pointer_up = move |_: PointerEvent| {
        let is_leaving = swipe.with_untracked(|swipe| swipe.out().is_some());
        if is_leaving || !is_dismissible() {
            return;
        }
        let now = now_ms();
        let mut end = SwipeEnd::Ignored;
        swipe.update(|swipe| end = swipe.release(now, swipe_directions));
        let is_swiped = swipe.with_untracked(Swipe::is_swiped);
        shown_swiped.set(is_swiped);
        match end {
            SwipeEnd::Dismiss(_) => {
                offset_before_remove.set(offset.get_untracked());
                call_on_dismiss();
                delete_toast();
            }
            SwipeEnd::Reset => swipe_amount.set(Some(SwipeAmount::default())),
            SwipeEnd::Ignored => {}
        }
    };
    let on_pointer_move = move |event: PointerEvent| {
        let is_tracking = swipe.with_untracked(Swipe::is_tracking);
        if !is_tracking || !is_dismissible() {
            return;
        }
        let has_selection = page_has_selection();
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let mut moved = None;
        swipe.update(|swipe| moved = swipe.drag(x, y, swipe_directions, has_selection));
        if let Some(amount) = moved {
            swipe_amount.set(Some(amount));
        }
        let is_swiped = swipe.with_untracked(Swipe::is_swiped);
        let is_shown = shown_swiped.get_untracked();
        let turns_on = is_swiped && !is_shown;
        if turns_on {
            let _ = set_timeout_with_handle(show_swiped, Duration::ZERO);
        }
    };

    let classes = move || {
        record.with(|record| {
            stack
                .config
                .with_value(|config| toast_classes(config, record))
        })
    };
    let style = move || {
        let is_removed = removed.get();
        let shown = shown_offset(is_removed, offset_before_remove.get(), offset.get());
        let expands_always = stack.config.with_value(|config| config.expand);
        let height = initial_height.get();
        let initial_height = (!expands_always).then_some(height);
        let place = ToastPlace {
            index: index.get(),
            count: count.get(),
            offset: shown,
            initial_height,
        };
        let stack_style = stack
            .config
            .with_value(|config| config.defaults.style.clone());
        let own_style = record.with(|record| record.options.style.clone());
        let mut caller_styles = Vec::new();
        if let Some(stack_style) = &stack_style {
            caller_styles.push(stack_style.as_str());
        }
        if let Some(own_style) = &own_style {
            caller_styles.push(own_style.as_str());
        }
        let mut text = toast_style(place, &caller_styles);
        if let Some(amount) = swipe_amount.get() {
            let swipe_x = amount.x_value();
            let swipe_y = amount.y_value();
            text.push_str(&format!(
                ";--swipe-amount-x:{swipe_x};--swipe-amount-y:{swipe_y}"
            ));
        }
        text
    };
    let rich_colors = move || {
        let own = record.with(|record| record.options.rich_colors);
        let stack_colors = stack.config.with_value(|config| config.rich_colors);
        let chosen = own.or(stack_colors);
        chosen.map(bool_text)
    };
    let is_styled = move || {
        let is_custom = record.with(|record| record.custom.is_some());
        let own_unstyled = record.with(|record| record.options.unstyled == Some(true));
        let stack_unstyled = stack
            .config
            .with_value(|config| config.defaults.unstyled == Some(true));
        let is_unstyled = is_custom || own_unstyled || stack_unstyled;
        bool_text(!is_unstyled)
    };
    let invert = move || {
        let own = record.with(|record| record.options.invert);
        let stack_invert = stack.config.with_value(|config| config.invert);
        let chosen = invert_of(own, stack_invert);
        chosen.map(bool_text)
    };
    let is_expanded = move || {
        let is_open = stack.expanded.get();
        let expands_always = stack.config.with_value(|config| config.expand);
        let opens_on_mount = expands_always && mounted.get();
        bool_text(is_open || opens_on_mount)
    };
    let visible_toasts = stack.config.with_value(|config| config.visible_toasts);

    let close_button = move || {
        let record = record.get();
        stack.config.with_value(|config| {
            close_button_view(
                config,
                &record,
                is_dismissible,
                delete_toast,
                call_on_dismiss,
            )
        })
    };
    let icon = move || {
        let record = record.get();
        stack.config.with_value(|config| icon_view(config, &record))
    };
    let title = move || {
        record.with(|record| {
            let custom = record.custom.as_ref();
            if let Some(custom) = custom {
                return Some(custom.run());
            }
            let title = record.title.as_ref();
            title.map(ToastContent::render)
        })
    };
    let description = move || {
        let record = record.get();
        let content = record.options.description.as_ref()?;
        let class = stack
            .config
            .with_value(|config| description_classes(config, &record));
        let content = content.render();
        Some(view! { <div data-description="" class=class>{content}</div> })
    };
    let cancel = move || {
        let record = record.get();
        let cancel = record.options.cancel.clone()?;
        let style = record.options.cancel_button_style.clone();
        let stack_style = stack
            .config
            .with_value(|config| config.defaults.cancel_button_style.clone());
        let style = style.or(stack_style);
        let class = stack.config.with_value(|config| {
            part_classes(config, &record, |names| names.cancel_button.as_deref())
        });
        let on_click = move |event: MouseEvent| {
            if !is_dismissible() {
                return;
            }
            (cancel.on_click)(&event);
            delete_toast();
        };
        let label = cancel.label.render();
        Some(view! {
            <button data-button="true" data-cancel="true" style=style on:click=on_click class=class>
                {label}
            </button>
        })
    };
    let action = move || {
        let record = record.get();
        let action: ToastAction = record.options.action.clone()?;
        let style = record.options.action_button_style.clone();
        let stack_style = stack
            .config
            .with_value(|config| config.defaults.action_button_style.clone());
        let style = style.or(stack_style);
        let class = stack.config.with_value(|config| {
            part_classes(config, &record, |names| names.action_button.as_deref())
        });
        let on_click = move |event: MouseEvent| {
            (action.on_click)(&event);
            let is_kept = event.default_prevented();
            if is_kept {
                return;
            }
            delete_toast();
        };
        let label = action.label.render();
        Some(view! {
            <button data-button="true" data-action="true" style=style on:click=on_click class=class>
                {label}
            </button>
        })
    };
    let content_class = move || {
        record.with(|record| {
            stack
                .config
                .with_value(|config| part_classes(config, record, |names| names.content.as_deref()))
        })
    };
    let title_class = move || {
        record.with(|record| {
            stack
                .config
                .with_value(|config| part_classes(config, record, |names| names.title.as_deref()))
        })
    };

    // The list item carries more attributes than one element takes in
    // Leptos, so its handlers travel as a single spread group.
    let on_drag_end = move |_: ev::DragEvent| swipe.update(Swipe::drag_end);
    let pointer_handlers = (
        ev::on(ev::dragend, on_drag_end),
        ev::on(ev::pointerdown, on_pointer_down),
        ev::on(ev::pointerup, on_pointer_up),
        ev::on(ev::pointermove, on_pointer_move),
    );

    view! {
        <li
            tabindex="0"
            {..pointer_handlers}
            node_ref=node
            class=classes
            data-sonner-toast=""
            data-rich-colors=rich_colors
            data-styled=is_styled
            data-mounted=move || bool_text(mounted.get())
            data-promise=move || bool_text(record.with(|record| record.is_promise))
            data-swiped=move || bool_text(shown_swiped.get())
            data-removed=move || bool_text(removed.get())
            data-visible=move || bool_text(index.get() < visible_toasts)
            data-y-position=position.y()
            data-x-position=position.x()
            data-index=move || index.get().to_string()
            data-front=move || bool_text(index.get() == 0)
            data-swiping=move || bool_text(swipe.with(Swipe::is_swiping))
            data-dismissible=move || bool_text(record.with(|record| record.options.dismissible != Some(false)))
            data-type=move || record.with(|record| record.kind.map(ToastType::as_str))
            data-invert=invert
            data-swipe-out=move || bool_text(swipe.with(|swipe| swipe.out().is_some()))
            data-swipe-direction=move || swipe.with(|swipe| swipe.out().map(SwipeOut::as_str))
            data-expanded=is_expanded
            data-testid=move || record.with(|record| record.options.test_id.clone())
            style=style
        >
            {close_button}
            {icon}
            <div data-content="" class=content_class>
                <div data-title="" class=title_class>{title}</div>
                {description}
            </div>
            {cancel}
            {action}
        </li>
    }
    .into_any()
}

fn close_button_view(
    config: &StackConfig,
    record: &ToastRecord,
    is_dismissible: impl Fn() -> bool + Copy + Send + Sync + 'static,
    delete_toast: impl Fn() + Copy + Send + Sync + 'static,
    call_on_dismiss: impl Fn() + Copy + Send + Sync + 'static,
) -> Option<AnyView> {
    let has_close_button = record.options.close_button.unwrap_or(config.close_button);
    let is_custom = record.custom.is_some();
    let is_loading = record.kind == Some(ToastType::Loading);
    let shows = has_close_button && !is_custom && !is_loading;
    if !shows {
        return None;
    }
    let label = config.defaults.close_button_aria_label.clone();
    let label = label.unwrap_or_else(|| CLOSE_BUTTON_ARIA_LABEL.into());
    let class = part_classes(config, record, |names| names.close_button.as_deref());
    let glyph = config.icons.close.as_ref().map(ViewFn::run);
    let glyph = glyph.unwrap_or_else(|| view! { <XIcon size=12.0 stroke_width=1.5 /> }.into_any());
    let on_click = move |_: MouseEvent| {
        if !is_dismissible() {
            return;
        }
        delete_toast();
        call_on_dismiss();
    };
    let view = view! {
        <button
            aria-label=label
            data-disabled="false"
            data-close-button="true"
            on:click=on_click
            class=class
        >
            {glyph}
        </button>
    };
    Some(view.into_any())
}

/// The toast's icon: a loader while it waits, then its own icon or its
/// kind's. A promise's toast keeps the loader, hidden, once it settles.
fn icon_view(config: &StackConfig, record: &ToastRecord) -> Option<AnyView> {
    let own_icon = record.options.icon.clone().unwrap_or_default();
    let is_hidden = matches!(own_icon, ToastIcon::Hidden);
    let own_view = match &own_icon {
        ToastIcon::View(view) => Some(view.clone()),
        ToastIcon::Kind | ToastIcon::Hidden => None,
    };
    let has_kind = record.kind.is_some();
    let has_own = own_view.is_some();
    let has_slot = has_kind || has_own || record.is_promise;
    if !has_slot || is_hidden {
        return None;
    }
    let is_loading = record.kind == Some(ToastType::Loading);
    let loader = loader_view(config, record, is_loading, own_view.as_ref());
    let mut icon = None;
    if !is_loading {
        let kind_icon = config.icons.of_kind(record.kind).cloned();
        let shown = own_view.or(kind_icon);
        icon = shown.map(|view| view.run());
    }
    let class = part_classes(config, record, |names| names.icon.as_deref());
    let view = view! { <div data-icon="" class=class>{loader}{icon}</div> };
    Some(view.into_any())
}

fn loader_view(
    config: &StackConfig,
    record: &ToastRecord,
    is_loading: bool,
    own_view: Option<&ViewFn>,
) -> Option<AnyView> {
    if is_loading && let Some(own_view) = own_view {
        return Some(own_view.run());
    }
    let shows_loader = is_loading || record.is_promise;
    if !shows_loader {
        return None;
    }
    let loading_icon = config.icons.loading.as_ref()?;
    let loader_class = part_classes(config, record, |names| names.loader.as_deref());
    let class = join_classes(&[Some(loader_class.as_str()), Some("sonner-loader")]);
    let glyph = loading_icon.run();
    let view = view! { <div class=class data-visible=bool_text(is_loading)>{glyph}</div> };
    Some(view.into_any())
}
