use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

/// Checking the box opens a field below it and focuses it.
#[component]
pub fn Checkbox12() -> impl IntoView {
    let is_checked = RwSignal::new(false);
    let id = use_id();
    let description_id = format!("{id}-description");
    let panel_id = format!("{id}-panel");
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let checked = Signal::derive(move || is_checked.get());
    let open = Signal::derive(move || is_checked.get());
    Effect::new(move |_| {
        if is_checked.get()
            && let Some(element) = input_ref.get_untracked()
        {
            let _ = element.focus();
        }
    });
    view! {
        <div class="flex w-full items-start gap-2">
            <Checkbox
                id=id.clone()
                checked=checked
                on_checked_change=move |value: bool| is_checked.set(value)
                attr:aria-describedby=description_id.clone()
                attr:aria-controls=panel_id.clone()
            />
            <div class="grow">
                <div class="grid gap-1.5">
                    <Label attr:r#for=id.clone()>"Use a custom domain"</Label>
                    <p id=description_id.clone() class="text-muted-foreground text-xs">
                        "Serve the workspace from a domain you own."
                    </p>
                </div>
                <Collapsible open=open>
                    <CollapsibleContent id=panel_id.clone() keep_mounted=true class="-mx-1 px-1">
                        <div class="pt-3 pb-1">
                            <Input
                                node_ref=input_ref
                                attr:placeholder="projects.example.com"
                                attr:aria-label="Custom domain"
                            />
                        </div>
                    </CollapsibleContent>
                </Collapsible>
            </div>
        </div>
    }
}
