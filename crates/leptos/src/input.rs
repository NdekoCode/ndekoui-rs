use leptos::ev;
use leptos::html;
use leptos::prelude::*;

use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};

const ENTER: &str = "Enter";

fn starting_value_of(value: MaybeProp<String>, default_value: MaybeProp<String>) -> Option<String> {
    let held = value.get_untracked();
    held.or_else(|| default_value.get_untracked())
}

fn put_caret_at_end(node: NodeRef<html::Input>) {
    let Some(input) = node.get() else {
        return;
    };
    let shown = input.value();
    let units = shown.encode_utf16().count();
    let Ok(end) = u32::try_from(units) else {
        return;
    };
    let _ = input.set_selection_range(end, end);
}

fn follow_value(node: NodeRef<html::Input>, value: MaybeProp<String>) {
    let Some(current) = value.get() else {
        return;
    };
    let Some(input) = node.get() else {
        return;
    };
    let shown = input.value();
    if shown == current {
        return;
    }
    input.set_value(&current);
}

fn restore_refused_value(node: NodeRef<html::Input>, value: MaybeProp<String>) {
    request_animation_frame(move || {
        let held = value.try_get_untracked().flatten();
        let Some(held) = held else {
            return;
        };
        let input = node.try_get_untracked().flatten();
        let Some(input) = input else {
            return;
        };
        let shown = input.value();
        if shown == held {
            return;
        }
        input.set_value(&held);
    });
}

#[component]
pub fn Input(
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] default_value: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] aria_describedby: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] node_ref: Option<NodeRef<html::Input>>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let chosen_id = use_labelable_id(id);
    let is_disabled = Signal::derive(move || {
        let field_disabled = field.is_some_and(FieldContext::is_disabled);
        let own_disabled = disabled.get();
        field_disabled || own_disabled
    });
    let state = Signal::derive(move || {
        let disabled_now = is_disabled.get();
        control_state_of(field, disabled_now)
    });
    let labelled_by = move || labelable.and_then(Labelable::label_id);
    let described_by = move || {
        let own = aria_describedby.get();
        let Some(labelable) = labelable else {
            return own;
        };
        labelable.described_by(own.as_deref())
    };
    let starting_value = starting_value_of(value, default_value);
    let node = node_ref.unwrap_or_default();
    Effect::new(move |_| put_caret_at_end(node));
    Effect::new(move |_| follow_value(node, value));
    if let Some(field) = field {
        join_field(field, node, value);
    }
    let change_value = move |event: ev::Event| {
        let typed = event_target_value(&event);
        if let Some(callback) = on_value_change {
            callback.run(typed.clone());
        }
        let is_held = value.get_untracked().is_some();
        if is_held {
            restore_refused_value(node, value);
            return;
        }
        let Some(field) = field else {
            return;
        };
        let is_dirty = field.is_dirty_value(&typed);
        field.set_dirty(is_dirty);
        let is_filled = !typed.is_empty();
        field.set_filled(is_filled);
        let is_cancelled = event.default_prevented();
        if !is_cancelled {
            field.change(typed);
        }
    };
    let focus = move |_: ev::FocusEvent| {
        let Some(field) = field else {
            return;
        };
        let can_focus = !is_disabled.get_untracked();
        if can_focus {
            field.set_focused(true);
        }
    };
    let blur = move |_: ev::FocusEvent| {
        let Some(field) = field else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if validates {
            commit_shown_value(field, node);
        }
    };
    let key_down = move |event: ev::KeyboardEvent| {
        let Some(field) = field else {
            return;
        };
        let is_enter = event.key() == ENTER;
        if !is_enter {
            return;
        }
        field.set_touched(true);
        commit_shown_value(field, node);
    };

    view! {
        <input
            node_ref=node
            id=chosen_id
            class=move || class.get()
            disabled=move || is_disabled.get()
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
            aria-labelledby=labelled_by
            aria-describedby=described_by
            aria-invalid=move || state.get().aria_invalid(false)
            value=starting_value
            on:input=change_value
            on:focus=focus
            on:blur=blur
            on:keydown=key_down
        />
    }
}

fn join_field(field: FieldContext, node: NodeRef<html::Input>, value: MaybeProp<String>) {
    Effect::new(move |_| {
        let Some(input) = node.get() else {
            return;
        };
        let held = value.get();
        let shown = held.unwrap_or_else(|| input.value());
        let is_filled = !shown.is_empty();
        field.set_filled(is_filled);
        field.register_control(input);
    });
    Effect::new(move |previous: Option<Option<String>>| {
        let current = value.get();
        let Some(before) = previous else {
            return current;
        };
        let has_changed = before != current;
        if !has_changed {
            return current;
        }
        let Some(held) = current.clone() else {
            return current;
        };
        let is_dirty = field.is_dirty_value(&held);
        field.set_dirty(is_dirty);
        field.change(held);
        current
    });
    on_cleanup(move || field.forget_control());
}

fn commit_shown_value(field: FieldContext, node: NodeRef<html::Input>) {
    let Some(input) = node.get_untracked() else {
        return;
    };
    let shown = input.value();
    field.commit(shown);
}
