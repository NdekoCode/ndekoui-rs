use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::field::FieldState;
use ndekoui_core::menu::{PressRelease, TriggerPress, press_opens, release_cancels_open};
use ndekoui_core::popup::{OpenChangeReason, open_attribute};
use ndekoui_core::select::{has_selected_value, selected_label};
use web_sys::{Element, Event, EventTarget, FocusEvent, KeyboardEvent, MouseEvent, PointerEvent};

use super::{SelectContext, TRUE, use_select};
use crate::button::{Button, bool_text, presence};
use crate::dialog::{click_interaction, interaction_of};
use crate::labelable::{Labelable, use_labelable_id};
use crate::list_navigation::{is_typeable, is_virtual_pointer};
use crate::listener::listen_once;
use crate::menu::{
    VIRTUAL, is_inside, is_mouse_like, is_mouse_within_bounds, is_press, is_press_or_key,
    virtual_or,
};

const COMBOBOX: &str = "combobox";
const LISTBOX: &str = "listbox";
const MOUSE_UP: &str = "mouseup";
const FOCUSABLE: i32 = 0;
const UNFOCUSABLE: i32 = -1;

#[derive(Clone, Copy)]
struct Trigger {
    context: SelectContext,
    press_pointer: StoredValue<Option<String>>,
    last_pointer: StoredValue<String>,
    frame: StoredValue<u64>,
}

#[component]
pub fn SelectTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_select();
    let select = context.select;
    use_labelable_id(id);
    let id = Signal::derive(move || {
        let own = id.get();
        own.unwrap_or_else(|| select.id.get())
    });
    let trigger = Trigger {
        context,
        press_pointer: StoredValue::new(None),
        last_pointer: StoredValue::new(String::new()),
        frame: StoredValue::new(0),
    };
    let labelable = Labelable::around();
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_root = select.disabled.get();
        own || from_root
    });
    let tab_index = Signal::derive(move || {
        let is_disabled = is_disabled.get();
        if is_disabled {
            return Some(UNFOCUSABLE);
        }
        Some(FOCUSABLE)
    });
    let expanded = move || {
        let is_open = select.open.get();
        bool_text(is_open)
    };
    let controls = move || {
        let is_open = select.open.get();
        if !is_open {
            return None;
        }
        Some(select.list_id())
    };
    let labelled_by = move || labelable.and_then(Labelable::label_id);
    let read_only = select.read_only.then_some(TRUE);
    let required = select.required.then_some(TRUE);
    let popup_open = move || {
        let is_open = select.open.get();
        open_attribute(is_open)
    };
    let data_read_only = presence(select.read_only);
    let popup_side = move || {
        let is_mounted = select.transition.is_mounted();
        let side = select.side.get();
        side.filter(|_| is_mounted)
    };
    let placeholder = move || {
        let value = select.value.get();
        let has_value = has_selected_value(value.as_deref());
        presence(!has_value)
    };
    let field = select.field;
    let field_state = Memo::new(move |_| {
        let field = field?;
        Some(field.state())
    });
    let touched = move || field_state.get().and_then(|state| state.data_touched());
    let dirty = move || field_state.get().and_then(|state| state.data_dirty());
    let valid = move || field_state.get().and_then(|state| state.data_valid());
    let invalid = move || field_state.get().and_then(|state| state.data_invalid());
    let filled = move || field_state.get().and_then(|state| state.data_filled());
    let focused = move || field_state.get().and_then(|state| state.data_focused());
    let aria_invalid = move || {
        let state = field_state.get()?;
        let is_invalid = is_invalid_state(state);
        is_invalid.then_some(TRUE)
    };
    let on_mouse_down = Callback::new(move |event: ev::MouseEvent| trigger.mouse_down(&event));
    let on_click = Callback::new(move |event: ev::MouseEvent| trigger.click(&event));
    let on_pointer_down =
        Callback::new(move |event: ev::PointerEvent| trigger.pointer_down(&event));
    let on_key_down = Callback::new(move |event: ev::KeyboardEvent| trigger.key_down(&event));
    let focus = move |event: ev::FocusEvent| trigger.focus(&event);
    let blur = move |event: ev::FocusEvent| trigger.blur(&event);
    let pointer_enter = move |event: ev::PointerEvent| {
        context.navigation.trigger_pointer(&event);
    };
    let focus_out = move |event: ev::FocusEvent| {
        context.typeahead.focus_out(&event);
    };
    Effect::new(move |_| {
        let trigger_id = id.get();
        let found = document().get_element_by_id(&trigger_id);
        select.trigger.set(found);
    });
    on_cleanup(move || {
        let _ = select.trigger.try_set(None);
    });
    let children = StoredValue::new(children);
    view! {
        <AttributeInterceptor let:attrs>
            <Button
                class=class
                disabled=is_disabled
                tabindex=tab_index
                role=COMBOBOX
                on_click=on_click
                on_mouse_down=on_mouse_down
                on_pointer_down=on_pointer_down
                on_key_down=on_key_down
                attr:id=move || id.get()
                attr:aria-expanded=expanded
                attr:aria-haspopup=LISTBOX
                attr:aria-controls=controls
                attr:aria-labelledby=labelled_by
                attr:aria-readonly=read_only
                attr:aria-required=required
                attr:aria-invalid=aria_invalid
                attr:data-popup-open=popup_open
                attr:data-pressed=popup_open
                attr:data-readonly=data_read_only
                attr:data-popup-side=popup_side
                attr:data-placeholder=placeholder
                attr:data-touched=touched
                attr:data-dirty=dirty
                attr:data-valid=valid
                attr:data-invalid=invalid
                attr:data-filled=filled
                attr:data-focused={focused}
                {..attrs}
                on:focus=focus
                on:blur=blur
                on:focusout=focus_out
                on:pointerenter=pointer_enter
            >
                {children.with_value(|children| children())}
            </Button>
        </AttributeInterceptor>
    }
}

fn is_invalid_state(state: FieldState) -> bool {
    state.valid == Some(false)
}

impl Trigger {
    fn mouse_down(self, event: &MouseEvent) {
        self.arm_release();
        self.context.navigation.trigger_click(event);
        self.press_down(event);
    }

    fn click(self, event: &MouseEvent) {
        self.note_open_method_of_click(event);
        self.context.navigation.trigger_click(event);
        let pointer = self.press_pointer.get_value();
        let follows_press = pointer.is_some();
        if follows_press {
            self.press_pointer.set_value(None);
            return;
        }
        let next_open = self.next_open(is_press_or_key);
        let event: &Event = event.as_ref();
        self.press(next_open, event.clone());
    }

    fn pointer_down(self, event: &PointerEvent) {
        self.note_open_method_of_pointer(event);
        self.context.navigation.trigger_pointer(event);
        let pointer_type = event.pointer_type();
        let is_mouse_like = is_mouse_like(&pointer_type);
        let is_virtual = is_mouse_like && is_virtual_pointer(event);
        let pointer = virtual_or(is_virtual, pointer_type);
        self.press_pointer.set_value(Some(pointer));
    }

    fn key_down(self, event: &KeyboardEvent) {
        self.context.typeahead.key_down(event);
        self.context.navigation.trigger_key_down(event);
        self.press_pointer.set_value(None);
    }

    fn focus(self, event: &FocusEvent) {
        let select = self.context.select;
        let is_disabled = select.disabled.get_untracked();
        if let Some(field) = select.field {
            field.set_focused(!is_disabled);
        }
        let event: &Event = event.as_ref();
        self.context.navigation.trigger_focus(event);
        set_timeout(
            move || {
                let _ = select.force_mount.try_set(true);
            },
            std::time::Duration::ZERO,
        );
    }

    fn blur(self, event: &FocusEvent) {
        let select = self.context.select;
        let next = event.related_target();
        let next = next.and_then(|target| target.dyn_into::<Element>().ok());
        let positioner = select.positioner.get_untracked();
        let stays = is_inside(positioner.as_ref(), next.as_ref());
        if stays {
            return;
        }
        select.blur_field();
    }

    fn press_down(self, event: &MouseEvent) {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        let next_open = self.next_open(is_press);
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let on_typeable = target.as_ref().is_some_and(is_typeable);
        let pointer = self.press_pointer.get_value();
        let is_virtual = pointer.as_deref() == Some(VIRTUAL);
        let is_immediate = on_typeable || is_virtual;
        let event: &Event = event.as_ref();
        let event = event.clone();
        if is_immediate {
            self.press(next_open, event);
            return;
        }
        let run = self.next_frame();
        request_animation_frame(move || {
            let current = self.frame.try_get_value();
            let is_current = current == Some(run);
            if !is_current {
                return;
            }
            self.press(next_open, event);
        });
    }

    fn next_open(self, counts_as_press: fn(&str) -> bool) -> bool {
        let select = self.context.select;
        let open = select.open.get_untracked();
        let opening_event = select.opening_event();
        let opened_by_press = opening_event.as_deref().map(counts_as_press);
        press_opens(TriggerPress {
            open,
            on_active_trigger: true,
            toggles: true,
            sticks_if_open: false,
            opened_by_press,
        })
    }

    fn press(self, next_open: bool, event: Event) {
        let select = self.context.select;
        select.set_open(next_open, OpenChangeReason::TriggerPress, Some(event));
    }

    fn next_frame(self) -> u64 {
        let current = self.frame.get_value();
        let next = current + 1;
        self.frame.set_value(next);
        next
    }

    fn arm_release(self) {
        let select = self.context.select;
        let is_open = select.open.get_untracked();
        if is_open {
            return;
        }
        set_timeout(
            move || {
                let page: EventTarget = document().into();
                listen_once(&page, MOUSE_UP, move |event| self.released(&event));
            },
            std::time::Duration::ZERO,
        );
    }

    fn released(self, event: &Event) {
        let select = self.context.select;
        let trigger = select.trigger.try_get_untracked().flatten();
        let Some(trigger) = trigger else {
            return;
        };
        let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let positioner = select.positioner.get_untracked();
        let release = PressRelease {
            on_trigger: is_inside(Some(&trigger), target.as_ref()),
            in_positioner: is_inside(positioner.as_ref(), target.as_ref()),
            in_tree: false,
            within_trigger_bounds: is_mouse_within_bounds(mouse_event, &trigger),
        };
        let cancels = release_cancels_open(release);
        if !cancels {
            return;
        }
        let event = event.clone();
        select.set_open(false, OpenChangeReason::CancelOpen, Some(event));
    }

    fn note_open_method_of_pointer(self, event: &PointerEvent) {
        let is_prevented = event.default_prevented();
        if is_prevented {
            return;
        }
        let pointer_type = event.pointer_type();
        self.last_pointer.set_value(pointer_type.clone());
        self.note_open_method(&pointer_type);
    }

    fn note_open_method_of_click(self, event: &MouseEvent) {
        let interaction = click_interaction(event, self.last_pointer);
        self.note_open_method(&interaction);
    }

    fn note_open_method(self, interaction: &str) {
        let select = self.context.select;
        let is_open = select.open.get_untracked();
        if is_open {
            return;
        }
        let method = interaction_of(interaction);
        select.open_method.set(method);
    }
}

#[component]
pub fn SelectValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let select = use_select().select;
    let has_value = move || {
        let value = select.value.get();
        has_selected_value(value.as_deref())
    };
    let text = move || {
        let shows_value = has_value();
        let given_placeholder = placeholder.get();
        let shows_placeholder = !shows_value && given_placeholder.is_some();
        if shows_placeholder {
            return given_placeholder.unwrap_or_default();
        }
        let value = select.value.get();
        select
            .labels
            .with(|labels| selected_label(value.as_deref(), labels).to_string())
    };
    let data_placeholder = move || {
        let shows_value = has_value();
        presence(!shows_value)
    };
    let Some(label_view) = select.label_view else {
        return view! {
            <span class=move || class.get() data-placeholder=data_placeholder>
                {text}
            </span>
        }
        .into_any();
    };
    let label = move || {
        let shows_value = has_value();
        if !shows_value {
            return text().into_any();
        }
        let value = select.value.get().unwrap_or_default();
        label_view.run(value)
    };
    view! {
        <span class=move || class.get() data-placeholder=data_placeholder>
            {label}
        </span>
    }
    .into_any()
}

#[component]
pub fn SelectIcon(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let select = use_select().select;
    let popup_open = move || {
        let is_open = select.open.get();
        open_attribute(is_open)
    };
    view! {
        <span aria-hidden=TRUE class=move || class.get() data-popup-open=popup_open>
            {children()}
        </span>
    }
}
