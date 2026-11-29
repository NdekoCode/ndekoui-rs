use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

/// Picking the first option opens a field below it and focuses it.
#[component]
pub fn Radio05() -> Element {
    let mut delivery = use_signal(|| "home".to_string());
    let id = use_id();
    let pickup_id = format!("{id}-pickup");
    let home_id = format!("{id}-home");
    let panel_id = format!("{id}-panel");
    let is_pickup = delivery() == "pickup";
    let mut input_ref = use_signal(|| None::<std::rc::Rc<MountedData>>);
    use_effect(move || {
        let is_pickup = delivery() == "pickup";
        if is_pickup && let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    });
    rsx! {
        RadioGroup {
            value: "{delivery()}",
            on_value_change: move |value: String| delivery.set(value),
            aria_label: "Delivery",
            class: "w-full gap-6",
            div { class: "flex items-start gap-2",
                RadioGroupItem {
                    value: "pickup",
                    id: "{pickup_id}",
                    aria_describedby: "{pickup_id}-description",
                    aria_controls: "{panel_id}",
                }
                div { class: "grow",
                    div { class: "grid gap-1.5",
                        Label { r#for: "{pickup_id}", "Deliver to a pickup point" }
                        p {
                            id: "{pickup_id}-description",
                            class: "text-muted-foreground text-xs",
                            "Collect the parcel from a shop near you."
                        }
                    }
                    Collapsible { open: is_pickup,
                        CollapsibleContent {
                            id: "{panel_id}",
                            keep_mounted: true,
                            class: "-mx-1 px-1",
                            div { class: "pt-3 pb-1",
                                Input {
                                    onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                                    placeholder: "Postcode",
                                    aria_label: "Postcode of the pickup point",
                                }
                            }
                        }
                    }
                }
            }
            div { class: "flex items-start gap-2",
                RadioGroupItem {
                    value: "home",
                    id: "{home_id}",
                    aria_describedby: "{home_id}-description",
                }
                div { class: "grid grow gap-1.5",
                    Label { r#for: "{home_id}", "Deliver to my address" }
                    p {
                        id: "{home_id}-description",
                        class: "text-muted-foreground text-xs",
                        "The courier brings it to your door."
                    }
                }
            }
        }
    }
}
