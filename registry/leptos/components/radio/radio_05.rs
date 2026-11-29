use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::collapsible::{Collapsible, CollapsibleContent};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

/// Picking the first option opens a field below it and focuses it.
#[component]
pub fn Radio05() -> impl IntoView {
    let delivery = RwSignal::new("home".to_string());
    let id = use_id();
    let pickup_id = format!("{id}-pickup");
    let home_id = format!("{id}-home");
    let panel_id = format!("{id}-panel");
    let is_pickup = move || delivery.get() == "pickup";
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let value = Signal::derive(move || delivery.get());
    let aria_describedby = format!("{pickup_id}-description");
    let id_2 = format!("{pickup_id}-description");
    let open = Signal::derive(is_pickup);
    let aria_describedby_2 = format!("{home_id}-description");
    let id_3 = format!("{home_id}-description");
    Effect::new(move |_| {
        let is_pickup = delivery.get() == "pickup";
        if is_pickup && let Some(element) = input_ref.get_untracked() {
            let _ = element.focus();
        }
    });
    view! {
        <RadioGroup
            value=value
            on_value_change=move |value: String| delivery.set(value)
            attr:aria-label="Delivery"
            class="w-full gap-6"
        >
            <div class="flex items-start gap-2">
                <RadioGroupItem
                    value="pickup"
                    id=pickup_id.clone()
                    attr:aria-describedby=aria_describedby
                    attr:aria-controls=panel_id.clone()
                />
                <div class="grow">
                    <div class="grid gap-1.5">
                        <Label attr:r#for=pickup_id.clone()>"Deliver to a pickup point"</Label>
                        <p id=id_2 class="text-muted-foreground text-xs">
                            "Collect the parcel from a shop near you."
                        </p>
                    </div>
                    <Collapsible open=open>
                        <CollapsibleContent
                            id=panel_id.clone()
                            keep_mounted=true
                            class="-mx-1 px-1"
                        >
                            <div class="pt-3 pb-1">
                                <Input
                                    node_ref=input_ref
                                    attr:placeholder="Postcode"
                                    attr:aria-label="Postcode of the pickup point"
                                />
                            </div>
                        </CollapsibleContent>
                    </Collapsible>
                </div>
            </div>
            <div class="flex items-start gap-2">
                <RadioGroupItem
                    value="home"
                    id=home_id.clone()
                    attr:aria-describedby=aria_describedby_2
                />
                <div class="grid grow gap-1.5">
                    <Label attr:r#for=home_id.clone()>"Deliver to my address"</Label>
                    <p id=id_3 class="text-muted-foreground text-xs">
                        "The courier brings it to your door."
                    </p>
                </div>
            </div>
        </RadioGroup>
    }
}
