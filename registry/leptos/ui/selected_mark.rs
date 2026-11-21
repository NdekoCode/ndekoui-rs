use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

const SELECTED_MARK: &str = "chip-3d inline-flex size-[18px] shrink-0 items-center justify-center rounded-full [--chip:var(--primary)]";

/// Whether the label is there to be read: an empty one is not, as in
/// ndekoui.
fn is_labelled(label: Option<&str>) -> bool {
    let Some(text) = label else {
        return false;
    };
    !text.is_empty()
}

/// The value of `aria-hidden`: a mark without a label leaves the row to say
/// it is selected.
fn hidden_of(is_labelled: bool) -> &'static str {
    if is_labelled {
        return "false";
    }
    "true"
}

/// The tick that marks the chosen row of a list, on a chip in the primary
/// colour. Its other attributes reach the `<span>` through `attr:`.
#[component]
pub fn SelectedMark(
    /// Read by screen readers. Leave it out when the row already says it is
    /// selected, with `aria-checked` or `aria-selected`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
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
