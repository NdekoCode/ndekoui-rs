use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

/// Checking the box opens a field below it and focuses it.
#[component]
pub fn Checkbox12() -> Element {
    let mut is_checked = use_signal(|| false);
    let id = use_id();
    let description_id = format!("{id}-description");
    let panel_id = format!("{id}-panel");
    let mut input_ref = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let checked = is_checked();
    let open = is_checked();
    use_effect(move || {
        if is_checked()
            && let Some(element) = input_ref()
        {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    });
    rsx! {
        div { class: "flex w-full items-start gap-2",
            Checkbox {
                id: "{id}",
                checked,
                on_checked_change: move |value: bool| is_checked.set(value),
                aria_describedby: "{description_id}",
                aria_controls: "{panel_id}",
            }
            div { class: "grow",
                div { class: "grid gap-1.5",
                    Label { r#for: "{id}", "Use a custom domain" }
                    p {
                        id: "{description_id}",
                        class: "text-muted-foreground text-xs",
                        "Serve the workspace from a domain you own."
                    }
                }
                Collapsible { open,
                    CollapsibleContent {
                        id: "{panel_id}",
                        keep_mounted: true,
                        class: "-mx-1 px-1",
                        div { class: "pt-3 pb-1",
                            Input {
                                onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                                placeholder: "projects.example.com",
                                aria_label: "Custom domain",
                            }
                        }
                    }
                }
            }
        }
    }
}
