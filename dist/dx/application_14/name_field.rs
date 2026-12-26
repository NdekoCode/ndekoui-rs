use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PencilIcon;

const RENAME_INPUT: &str = "bg-card text-foreground ring-ring/25 w-full min-w-0 rounded-sm px-1 text-base ring-[3px] outline-none select-text md:text-[13px]";

const NAME_BUTTON: &str = "group/name hover:bg-foreground/5 focus-visible:ring-ring/25 -mx-1 flex h-6 min-w-0 cursor-text items-center gap-1.5 rounded-sm px-1 text-start font-medium outline-none focus-visible:ring-[3px]";

const PENCIL: &str = "text-muted-foreground size-3 shrink-0 opacity-0 transition-opacity duration-150 group-hover/name:opacity-100 group-focus-visible/name:opacity-100";

const SELECT_FOCUSED: &str = "document.activeElement?.select?.();";

fn new_name_of(next: &str, value: &str) -> Option<String> {
    let name = next.trim();
    let is_filled = !name.is_empty();
    let is_new_name = is_filled && name != value;
    if !is_new_name {
        return None;
    }
    Some(name.to_string())
}

fn settle_once(
    mut is_settled: CopyValue<bool>,
    on_settle: EventHandler<(Option<String>, bool)>,
    next: &str,
    value: &str,
    is_from_key: bool,
) {
    if *is_settled.peek() {
        return;
    }
    is_settled.set(true);
    let name = new_name_of(next, value);
    on_settle.call((name, is_from_key));
}

fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
pub fn RenameInput(
    value: String,
    label: String,
    on_settle: EventHandler<(Option<String>, bool)>,
    #[props(into)] class: Option<String>,
) -> Element {
    let first = value.clone();
    let mut draft = use_signal(move || first);
    let is_settled = use_hook(|| CopyValue::new(false));
    let key_value = value.clone();
    let settle_from_keys = move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            let typed = draft.peek().clone();
            settle_once(is_settled, on_settle, &typed, &key_value, true);
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            event.stop_propagation();
            settle_once(is_settled, on_settle, &key_value, &key_value, true);
        }
    };
    let blur_value = value;
    let settle_on_blur = move |_: FocusEvent| {
        let typed = draft.peek().clone();
        settle_once(is_settled, on_settle, &typed, &blur_value, false);
    };
    let type_in = move |event: FormEvent| {
        let text = event.value();
        draft.set(text);
    };
    let select_all = move |_: FocusEvent| {
        let _ = document::eval(SELECT_FOCUSED);
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[RENAME_INPUT, &caller_classes]);
    rsx! {
        input {
            value: "{draft}",
            aria_label: label,
            oninput: type_in,
            onmounted: focus_mounted,
            onfocus: select_all,
            onkeydown: settle_from_keys,
            onblur: settle_on_blur,
            class: classes,
        }
    }
}

#[component]
pub fn NameField(
    value: String,
    #[props(into)] label: String,
    #[props(into)] action: String,
    on_rename: EventHandler<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut should_focus = use_hook(|| CopyValue::new(false));
    let settle = move |(name, is_from_key): (Option<String>, bool)| {
        is_editing.set(false);
        if let Some(name) = name {
            on_rename.call(name);
        }
        if is_from_key {
            should_focus.set(true);
        }
    };
    let focus_if_asked = move |event: MountedEvent| {
        let is_asked = *should_focus.peek();
        if !is_asked {
            return;
        }
        should_focus.set(false);
        focus_mounted(event);
    };
    let caller_classes = class.unwrap_or_default();
    if is_editing() {
        let input_class = cn(&["h-6 font-medium", &caller_classes]);
        return rsx! {
            RenameInput {
                value,
                label,
                on_settle: settle,
                class: input_class,
            }
        };
    }
    let button_class = cn(&[NAME_BUTTON, &caller_classes]);
    let aria_label = format!("{action}: {value}");
    rsx! {
        button {
            r#type: "button",
            aria_label,
            onclick: move |_| is_editing.set(true),
            onmounted: focus_if_asked,
            class: button_class,
            span { class: "min-w-0 truncate", "{value}" }
            PencilIcon { class: PENCIL }
        }
    }
}
