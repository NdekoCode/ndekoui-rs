use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

const SELECTED_MARK: &str = "chip-3d inline-flex size-[18px] shrink-0 items-center justify-center rounded-full [--chip:var(--primary)]";

fn is_labelled(label: Option<&str>) -> bool {
    let Some(text) = label else {
        return false;
    };
    !text.is_empty()
}

fn hidden_of(is_labelled: bool) -> &'static str {
    if is_labelled {
        return "false";
    }
    "true"
}

#[component]
pub fn SelectedMark(
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let labelled = move || {
        let chosen_label = label.get();
        is_labelled(chosen_label.as_deref())
    };
    let hidden = move || {
        let has_label = labelled();
        hidden_of(has_label)
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SELECTED_MARK, &caller_classes])
    };
    let spoken = move || {
        let has_label = labelled();
        if !has_label {
            return None;
        }
        let text = label.get();
        let words = view! { <span class="sr-only">{text}</span> };
        Some(words)
    };

    view! {
        <span data-slot="selected-mark" aria-hidden=hidden class=classes>
            <CheckIcon stroke_width=2.5 class="size-3" />
            {spoken}
        </span>
    }
}
