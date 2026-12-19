use leptos::prelude::*;
use ndekoui_leptos::aria_list_box::{
    Header, ListBox, ListBoxItem, ListBoxSection, SelectionMode, Separator,
};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::recipes::{CONTROL_RECIPE, MENU_ITEM, MENU_LABEL, MENU_SEPARATOR};
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;

struct Filling {
    id: &'static str,
    label: &'static str,
}

struct Section {
    name: &'static str,
    items: &'static [Filling],
}

static SECTIONS: [Section; 3] = [
    Section {
        name: "Veggies",
        items: &[
            Filling {
                id: "lettuce",
                label: "Lettuce",
            },
            Filling {
                id: "tomato",
                label: "Tomato",
            },
            Filling {
                id: "onion",
                label: "Onion",
            },
        ],
    },
    Section {
        name: "Protein",
        items: &[
            Filling {
                id: "ham",
                label: "Ham",
            },
            Filling {
                id: "tuna",
                label: "Tuna",
            },
            Filling {
                id: "tofu",
                label: "Tofu",
            },
        ],
    },
    Section {
        name: "Condiments",
        items: &[
            Filling {
                id: "mayonnaise",
                label: "Mayonnaise",
            },
            Filling {
                id: "mustard",
                label: "Mustard",
            },
            Filling {
                id: "ranch",
                label: "Ranch",
            },
        ],
    },
];

const LIST_BOX_LOOK: &str = "flex max-h-72 min-h-20 flex-col overflow-y-auto p-1 outline-none";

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

/// A list box of sandwich fillings in three sections, any number selected.
#[component]
pub fn Select51() -> impl IntoView {
    let label_id = use_id();
    let list_box = cn(&[CONTROL_RECIPE, LIST_BOX_LOOK, LIST_BOX_FOCUS]);
    let option = StoredValue::new(cn(&[MENU_ITEM, OPTION_LOOK]));
    let filling = move |item: &'static Filling| {
        view! {
            <ListBoxItem id=item.id text_value=item.label class=option.get_value() let:is_selected>
                {item.label}
                <SelectedMark class=mark_class_of(is_selected) />
            </ListBoxItem>
        }
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:id=label_id.clone()>"Sandwich fillings"</Label>
            <ListBox
                aria_labelledby=label_id
                selection_mode=SelectionMode::Multiple
                default_selected_keys=vec!["lettuce", "tuna"]
                class=list_box
            >
                {SECTIONS
                    .iter()
                    .enumerate()
                    .map(|(index, section)| {
                        let has_separator = index > 0;
                        view! {
                            {has_separator.then(|| view! { <Separator class=MENU_SEPARATOR /> })}
                            <ListBoxSection class="flex flex-col gap-0.5">
                                <Header class=MENU_LABEL>{section.name}</Header>
                                {section
                                    .items
                                    .iter()
                                    .map(filling)
                                    .collect_view()}
                            </ListBoxSection>
                        }
                    })
                    .collect_view()}
            </ListBox>
        </div>
    }
}
