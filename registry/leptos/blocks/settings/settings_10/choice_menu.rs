use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub label: String,
}

impl Choice {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
        }
    }
}

fn label_of(choices: &[Choice], value: &str) -> String {
    let found = choices.iter().find(|choice| choice.id == value);
    found.map_or_else(String::new, |choice| choice.label.clone())
}

#[component]
pub fn ChoiceMenu(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] choices: Signal<Vec<Choice>>,
    on_change: Callback<String>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let current = Memo::new(move |_| {
        let id = value.get();
        choices.with(|choices| label_of(choices, &id))
    });
    let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&look, "min-w-0 justify-between", class]);
    let trigger_label = move || format!("{label}: {}", current.get());
    let items = move || {
        let shown = choices.get();
        shown
            .into_iter()
            .map(|choice| {
                view! {
                    <DropdownMenuRadioItem value=choice.id close_on_click=true>
                        {choice.label}
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <span class="truncate">{move || current.get()}</span>
                <ChevronDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="max-h-72 w-52 overflow-y-auto">
                <DropdownMenuRadioGroup value=value on_value_change=on_change>
                    {items}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
