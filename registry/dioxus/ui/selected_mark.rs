use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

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
/// colour. Its other attributes reach the `<span>` through `attributes`.
#[component]
pub fn SelectedMark(
    /// Read by screen readers. Leave it out when the row already says it is
    /// selected, with `aria-checked` or `aria-selected`.
    #[props(into)]
    label: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let has_label = is_labelled(label.as_deref());
    let hidden = hidden_of(has_label);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SELECTED_MARK, &caller_classes]);
    let words = label.unwrap_or_default();

    rsx! {
        span {
            "data-slot": "selected-mark",
            "aria-hidden": hidden,
            class: classes,
            ..attributes,
            CheckIcon { stroke_width: 2.5, class: "size-3" }
            if has_label {
                span { class: "sr-only", "{words}" }
            }
        }
    }
}
