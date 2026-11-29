//! The combobox's demo, as `app/kit/_demos/forms-live.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::combobox::{
    Combobox, ComboboxChip, ComboboxChipRemove, ComboboxChips, ComboboxContent, ComboboxEmpty,
    ComboboxInput, ComboboxInputGroup, ComboboxItem, ComboboxList, ComboboxSelectTrigger,
    ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

/// The projects the first combobox offers, as value and label.
const PROJECTS: [(&str, &str); 6] = [
    ("website", "Website redesign"),
    ("mobile", "Mobile app"),
    ("brand", "Brand refresh"),
    ("billing", "Billing migration"),
    ("help", "Help center"),
    ("onboarding", "Onboarding flow"),
];

/// The labels the second combobox offers, as value and label.
const LABELS: [(&str, &str); 6] = [
    ("design", "Design"),
    ("bug", "Bug"),
    ("docs", "Docs"),
    ("research", "Research"),
    ("performance", "Performance"),
    ("accessibility", "Accessibility"),
];

/// The labels chosen at first: Design and Docs.
const INITIAL_LABELS: [&str; 2] = ["design", "docs"];

const SEARCH_ROW: &str = "hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3";

fn item_labels(entries: &[(&str, &str)]) -> Vec<ItemLabel> {
    let labels = entries
        .iter()
        .map(|(value, label)| ItemLabel::new(*value, *label));
    labels.collect()
}

fn label_of(value: &str) -> String {
    let found = LABELS.iter().find(|(candidate, _)| *candidate == value);
    let label = found.map(|(_, label)| *label);
    label.unwrap_or(value).to_string()
}

/// The input's placeholder: none once a label is chosen.
fn labels_placeholder_of(chosen: &[String]) -> &'static str {
    if chosen.is_empty() {
        return "Add labels";
    }
    ""
}

fn draw_item(item: ItemLabel) -> AnyView {
    let label = item.label;
    view! { <ComboboxItem value=item.value>{label.clone()}</ComboboxItem> }.into_any()
}

fn draw_chips(chosen: Vec<String>) -> AnyView {
    let chips = chosen.into_iter().map(|value| {
        let label = label_of(&value);
        let remove_label = format!("Remove {label}");
        let chip_label = label.clone();
        view! {
            <ComboboxChip attr:aria-label=chip_label>
                {label.clone()}
                <ComboboxChipRemove attr:aria-label=remove_label.clone() />
            </ComboboxChip>
        }
    });
    chips.collect_view().into_any()
}

/// A combobox that picks one project from a search in its popup, and one
/// that picks several labels drawn as chips.
#[component]
pub fn ComboboxDemo() -> impl IntoView {
    let initial: Vec<String> = INITIAL_LABELS.iter().map(ToString::to_string).collect();
    let chosen_labels = RwSignal::new(initial.clone());
    let on_labels_change = Callback::new(move |values: Vec<String>| chosen_labels.set(values));
    let labels_placeholder =
        Signal::derive(move || chosen_labels.with(|chosen| labels_placeholder_of(chosen)));
    view! {
        <div class="flex w-full max-w-xs flex-col gap-5">
            <Field>
                <FieldLabel>"Project"</FieldLabel>
                <Combobox items=item_labels(&PROJECTS)>
                    <ComboboxSelectTrigger placeholder="Pick a project" />
                    <ComboboxContent class="flex flex-col p-0">
                        <div class=SEARCH_ROW>
                            <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                            <ComboboxInput
                                class="h-full px-0"
                                attr:aria-label="Search projects"
                                attr:placeholder="Search projects"
                            />
                        </div>
                        <ComboboxEmpty>"No project matches your search."</ComboboxEmpty>
                        <ComboboxList
                            class="max-h-64 overflow-y-auto p-1 empty:hidden"
                            each=Callback::new(draw_item)
                        />
                    </ComboboxContent>
                </Combobox>
            </Field>
            <Field>
                <FieldLabel>"Labels"</FieldLabel>
                <Combobox
                    items=item_labels(&LABELS)
                    multiple=true
                    default_value=initial
                    on_value_change=on_labels_change
                >
                    <ComboboxInputGroup>
                        <ComboboxChips>
                            <ComboboxValue children=Callback::new(draw_chips) />
                            <ComboboxInput attr:placeholder=labels_placeholder />
                        </ComboboxChips>
                    </ComboboxInputGroup>
                    <ComboboxContent>
                        <ComboboxEmpty>"No label matches your search."</ComboboxEmpty>
                        <ComboboxList class="empty:hidden" each=Callback::new(draw_item) />
                    </ComboboxContent>
                </Combobox>
            </Field>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <ComboboxDemo /> }.into_any()
}
