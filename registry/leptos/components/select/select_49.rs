use leptos::prelude::*;
use ndekoui_leptos::aria_list_box::{ListBox, ListBoxItem, SelectionMode};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::recipes::{CONTROL_RECIPE, MENU_ITEM};
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;

struct Framework {
    id: &'static str,
    label: &'static str,
    is_disabled: bool,
}

static FRAMEWORKS: [Framework; 4] = [
    Framework {
        id: "react",
        label: "React",
        is_disabled: false,
    },
    Framework {
        id: "vue",
        label: "Vue",
        is_disabled: false,
    },
    Framework {
        id: "angular",
        label: "Angular",
        is_disabled: true,
    },
    Framework {
        id: "svelte",
        label: "Svelte",
        is_disabled: false,
    },
];

const LIST_BOX_LOOK: &str = "flex flex-col gap-0.5 p-1 outline-none";

const LIST_BOX_FOCUS: &str = "has-[[data-focus-visible]]:border-foreground/30 has-[[data-focus-visible]]:ring-ring/25 has-[[data-focus-visible]]:ring-[3px]";

const OPTION_LOOK: &str =
    "cursor-pointer pr-8 data-focused:bg-foreground/5 data-hovered:bg-foreground/5";

const MARK: &str =
    "absolute right-1.5 transition-[scale,opacity] duration-150 ease-(--ease-out-strong)";

fn mark_state_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "scale-100 opacity-100";
    }
    "scale-75 opacity-0 duration-100"
}

fn mark_class_of(is_selected: Signal<bool>) -> Signal<String> {
    Signal::derive(move || {
        let state = mark_state_of(is_selected.get());
        cn(&[MARK, state])
    })
}

/// A list box that keeps one framework selected, with one that cannot be
/// chosen.
#[component]
pub fn Select49() -> impl IntoView {
    let label_id = use_id();
    let list_box = cn(&[CONTROL_RECIPE, LIST_BOX_LOOK, LIST_BOX_FOCUS]);
    let option = StoredValue::new(cn(&[MENU_ITEM, OPTION_LOOK]));
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:id=label_id.clone()>"Framework"</Label>
            <ListBox
                aria_labelledby=label_id
                selection_mode=SelectionMode::Single
                default_selected_keys=vec!["svelte"]
                class=list_box
            >
                {FRAMEWORKS
                    .iter()
                    .map(|framework| {
                        view! {
                            <ListBoxItem
                                id=framework.id
                                text_value=framework.label
                                is_disabled=framework.is_disabled
                                class=option.get_value()
                                let:is_selected
                            >
                                {framework.label}
                                <SelectedMark class=mark_class_of(is_selected) />
                            </ListBoxItem>
                        }
                    })
                    .collect_view()}
            </ListBox>
        </div>
    }
}
