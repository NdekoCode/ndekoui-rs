use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct DensityOption {
    value: &'static str,
    label: &'static str,
}

const DENSITY_OPTIONS: [DensityOption; 3] = [
    DensityOption {
        value: "comfortable",
        label: "Comfortable",
    },
    DensityOption {
        value: "compact",
        label: "Compact",
    },
    DensityOption {
        value: "spacious",
        label: "Spacious",
    },
];

fn option_of(option: &'static DensityOption, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", option.value);
    let value = option.value;
    let text = option.label;
    view! {
        <div class="flex items-center gap-2">
            <RadioGroupItem value=value id=item_id.clone() />
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// A radio group whose picked option takes the info hue.
#[component]
pub fn Radio02() -> impl IntoView {
    let id = use_id();
    let density_options = {
        let id = id.clone();
        move || {
            let density_options = DENSITY_OPTIONS
                .iter()
                .map(|entry| option_of(entry, id.clone()));
            density_options.collect_view()
        }
    };
    view! {
        <RadioGroup
            default_value="comfortable"
            attr:aria-label="Row density"
            class="[--primary:var(--info)] [--ring:var(--info)]"
        >
            {density_options}
        </RadioGroup>
    }
}
