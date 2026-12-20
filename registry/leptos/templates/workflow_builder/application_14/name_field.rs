use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PencilIcon;

const RENAME_INPUT: &str = "bg-card text-foreground ring-ring/25 w-full min-w-0 rounded-sm px-1 text-base ring-[3px] outline-none select-text md:text-[13px]";

const NAME_BUTTON: &str = "group/name hover:bg-foreground/5 focus-visible:ring-ring/25 -mx-1 flex h-6 min-w-0 cursor-text items-center gap-1.5 rounded-sm px-1 text-start font-medium outline-none focus-visible:ring-[3px]";

const PENCIL: &str = "text-muted-foreground size-3 shrink-0 opacity-0 transition-opacity duration-150 group-hover/name:opacity-100 group-focus-visible/name:opacity-100";

/// The trimmed name when it says something new, else None.
fn new_name_of(next: &str, value: &str) -> Option<String> {
    let name = next.trim();
    let is_filled = !name.is_empty();
    let is_new_name = is_filled && name != value;
    if !is_new_name {
        return None;
    }
    Some(name.to_string())
}

/// A name edited where it stands: Enter keeps it, Escape gives it up, leaving the field keeps it.
#[component]
pub fn RenameInput(
    #[prop(into)] value: String,
    #[prop(into)] label: String,
    /// The name is None when nothing changed. The flag tells a key ended the edit, so the focus has
    /// to be put back.
    on_settle: Callback<(Option<String>, bool)>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let draft = RwSignal::new(value.clone());
    let saved = StoredValue::new(value);
    let is_settled = StoredValue::new(false);
    let input_ref = NodeRef::<html::Input>::new();
    // The field leaves the page when a key settles it, which blurs it: only the first of the two
    // counts.
    let settle = move |next: String, is_from_key: bool| {
        if is_settled.get_value() {
            return;
        }
        is_settled.set_value(true);
        let name = saved.with_value(|value| new_name_of(&next, value));
        on_settle.run((name, is_from_key));
    };
    let settle_from_keys = move |event: ev::KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            settle(draft.get_untracked(), true);
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            settle(saved.get_value(), true);
        }
    };
    let type_in = move |event: ev::Event| {
        let text = event_target_value(&event);
        draft.set(text);
    };
    let select_all = move |_: ev::FocusEvent| {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        input.select();
    };
    // Effects run after mount, and never on the server: the field takes the focus as it appears.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[RENAME_INPUT, &caller_classes])
    };
    view! {
        <input
            node_ref=input_ref
            prop:value=move || draft.get()
            aria-label=label
            on:input=type_in
            on:focus=select_all
            on:keydown=settle_from_keys
            on:blur=move |_| settle(draft.get_untracked(), false)
            class=classes
        />
    }
}

fn focus_later(button_ref: NodeRef<html::Button>) {
    request_animation_frame(move || {
        let Some(button) = button_ref.get_untracked() else {
            return;
        };
        let _ = button.focus();
    });
}

#[component]
pub fn NameField(
    #[prop(into)] value: Signal<String>,
    /// The name of the field: "Workflow name".
    #[prop(into)]
    label: String,
    /// What the button does, before the name: "Rename the workflow".
    #[prop(into)]
    action: String,
    on_rename: Callback<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let button_ref = NodeRef::<html::Button>::new();
    let label = StoredValue::new(label);
    let action = StoredValue::new(action);
    let settle = Callback::new(move |(name, is_from_key): (Option<String>, bool)| {
        is_editing.set(false);
        if let Some(name) = name {
            on_rename.run(name);
        }
        if is_from_key {
            focus_later(button_ref);
        }
    });
    let aria_label = move || {
        let name = value.get();
        action.with_value(|action| format!("{action}: {name}"))
    };
    move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        if is_editing.get() {
            let current = value.get_untracked();
            let field_label = label.get_value();
            let input_class = cn(&["h-6 font-medium", &caller_classes]);
            return view! {
                <RenameInput value=current label=field_label on_settle=settle class=input_class />
            }
            .into_any();
        }
        let button_class = cn(&[NAME_BUTTON, &caller_classes]);
        view! {
            <button
                node_ref=button_ref
                type="button"
                aria-label=aria_label
                on:click=move |_| is_editing.set(true)
                class=button_class
            >
                <span class="min-w-0 truncate">{move || value.get()}</span>
                <PencilIcon class=PENCIL />
            </button>
        }
        .into_any()
    }
}
