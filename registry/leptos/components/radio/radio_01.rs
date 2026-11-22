use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct VisibilityOption {
    value: &'static str,
    label: &'static str,
}

const VISIBILITY_OPTIONS: [VisibilityOption; 3] = [
    VisibilityOption {
        value: "everyone",
        label: "Everyone",
    },
    VisibilityOption {
        value: "members",
        label: "Members only",
    },
    VisibilityOption {
        value: "private",
        label: "Only me",
    },
];

fn option_of(option: &'static VisibilityOption, id: String) -> impl IntoView + use<> {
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

/// Three options stacked, one of them always picked.
#[component]
pub fn Radio01() -> impl IntoView {
    let id = use_id();
    let visibility_options = {
        let id = id.clone();
        move || {
            let visibility_options = VISIBILITY_OPTIONS
                .iter()
                .map(|entry| option_of(entry, id.clone()));
            visibility_options.collect_view()
        }
    };
    view! {
        <RadioGroup default_value="everyone" attr:aria-label="Project visibility">
            {visibility_options}
        </RadioGroup>
    }
}
