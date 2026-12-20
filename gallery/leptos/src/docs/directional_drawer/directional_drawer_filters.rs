//! The filters of an issue board in a drawer on the right.

use leptos::prelude::*;
use ndekoui_leptos::icons::FilterIcon;

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerClose, DirectionalDrawerContent,
    DirectionalDrawerDescription, DirectionalDrawerFooter, DirectionalDrawerHeader,
    DirectionalDrawerTitle, DirectionalDrawerTrigger, DrawerSide,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Status {
    id: &'static str,
    name: &'static str,
    count: u32,
}

const STATUSES: [Status; 4] = [
    Status {
        id: "backlog",
        name: "Backlog",
        count: 18,
    },
    Status {
        id: "progress",
        name: "In progress",
        count: 7,
    },
    Status {
        id: "review",
        name: "In review",
        count: 1,
    },
    Status {
        id: "done",
        name: "Done",
        count: 42,
    },
];

fn issues_label(count: u32) -> String {
    if count == 1 {
        return "Show 1 issue".to_string();
    }
    format!("Show {count} issues")
}

/// The issues of the chosen statuses.
fn total_of(selected: &[&str]) -> u32 {
    let shown = STATUSES
        .iter()
        .filter(|status| selected.contains(&status.id));
    shown.map(|status| status.count).sum()
}

#[component]
pub fn DirectionalDrawerFilters() -> impl IntoView {
    let selected = RwSignal::new(vec!["progress", "review"]);
    let label = move || selected.with(|selected| issues_label(total_of(selected)));
    let set_status = move |id: &'static str, is_checked: bool| {
        selected.update(|selected| {
            selected.retain(|known| *known != id);
            if is_checked {
                selected.push(id);
            }
        });
    };
    let rows = move || {
        STATUSES.map(|status| {
            let id = status.id;
            let field_id = format!("status-{id}");
            let is_checked = Signal::derive(move || selected.with(|known| known.contains(&id)));
            view! {
                <div class="flex items-center gap-2.5">
                    <Checkbox
                        id=field_id.clone()
                        checked=is_checked
                        on_checked_change=move |checked| set_status(id, checked)
                    />
                    <Label attr:r#for=field_id class="flex-1">
                        {status.name}
                    </Label>
                    <span class="text-muted-foreground text-xs tabular-nums">{status.count}</span>
                </div>
            }
        })
    };

    view! {
        <DirectionalDrawer>
            <DirectionalDrawerTrigger class=button_variants(
                ButtonVariant::Outline,
                ButtonSize::default(),
            )>
                <FilterIcon />
                "Filters"
            </DirectionalDrawerTrigger>
            <DirectionalDrawerContent side=DrawerSide::Right>
                <DirectionalDrawerHeader>
                    <DirectionalDrawerTitle>"Filters"</DirectionalDrawerTitle>
                    <DirectionalDrawerDescription>
                        "Choose which issues the board shows"
                    </DirectionalDrawerDescription>
                </DirectionalDrawerHeader>
                <fieldset class="flex flex-col gap-3">
                    <legend class="text-muted-foreground mb-2 text-xs">"Status"</legend>
                    {rows()}
                </fieldset>
                <DirectionalDrawerFooter>
                    <DirectionalDrawerClose class=button_variants(
                        ButtonVariant::default(),
                        ButtonSize::default(),
                    )>{label}</DirectionalDrawerClose>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        on_click=move |_| selected.set(Vec::new())
                    >
                        "Clear filters"
                    </Button>
                </DirectionalDrawerFooter>
            </DirectionalDrawerContent>
        </DirectionalDrawer>
    }
}
