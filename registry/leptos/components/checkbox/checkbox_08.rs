use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 3] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "next",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
];

fn framework_of(framework: &Framework, id: String) -> impl IntoView + use<> {
    let item_id = format!("{id}-{}", framework.value);
    let value = framework.value;
    let text = framework.label;
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=item_id.clone() value=value />
            <Label attr:r#for=item_id.clone()>{text}</Label>
        </div>
    }
}

/// Three checkboxes side by side.
#[component]
pub fn Checkbox08() -> impl IntoView {
    let id = use_id();
    let frameworks = FRAMEWORKS
        .iter()
        .map(|entry| framework_of(entry, id.clone()));
    let frameworks = frameworks.collect_view();
    view! { <div role="group" aria-label="Frameworks" class="flex gap-6">{frameworks}</div> }
}
