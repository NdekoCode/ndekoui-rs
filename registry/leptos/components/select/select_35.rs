use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, ReactBrandIcon};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const MARK_CLASS: &str = "text-muted-foreground size-4 shrink-0";

struct Framework {
    value: &'static str,
    name: &'static str,
    mark: fn() -> AnyView,
}

const FRAMEWORKS: &[Framework] = &[
    Framework {
        value: "react",
        name: "React",
        mark: react_mark,
    },
    Framework {
        value: "nextjs",
        name: "Next.js",
        mark: nextjs_mark,
    },
    Framework {
        value: "gatsby",
        name: "Gatsby",
        mark: gatsby_mark,
    },
];

fn react_mark() -> AnyView {
    let props = IconProps::builder().class(MARK_CLASS).build();
    ReactBrandIcon(props)
}

fn nextjs_mark() -> AnyView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class=MARK_CLASS
        >
            <circle cx="12" cy="12" r="9" />
            <path d="M9 15.5v-7l7.5 10" />
            <path d="M15 8.5v4.5" />
        </svg>
    }
    .into_any()
}

fn gatsby_mark() -> AnyView {
    view! {
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class=MARK_CLASS
        >
            <circle cx="12" cy="12" r="9" />
            <path d="M3.5 13.5 10.5 20.5" />
            <path d="M6 6.5 17.5 18" />
            <path d="M13 12h8" />
        </svg>
    }
    .into_any()
}

fn framework_name(framework: &'static Framework) -> impl IntoView + use<> {
    let mark = (framework.mark)();
    let text = framework.name;
    view! {
        <span class="flex min-w-0 items-center gap-2">
            {mark}
            <span class="truncate">{text}</span>
        </span>
    }
}

/// The name the trigger shows for a value, with its mark, or the value
/// itself when no row holds it.
fn draw_framework_label(value: String) -> AnyView {
    let found = FRAMEWORKS.iter().find(|framework| framework.value == value);
    let Some(framework) = found else {
        return value.into_any();
    };
    framework_name(framework).into_any()
}

fn framework_of(framework: &'static Framework) -> impl IntoView + use<> {
    let value = framework.value;
    let label = framework.name;
    view! {
        <SelectItem value=value label=label>
            {framework_name(framework)}
        </SelectItem>
    }
}

/// Frameworks with their marks, Next.js picked by default.
#[component]
pub fn Select35() -> impl IntoView {
    let frameworks = move || {
        let frameworks = FRAMEWORKS.iter().map(framework_of);
        frameworks.collect_view()
    };
    let label_view = Callback::new(draw_framework_label);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Framework"</FieldLabel>
            <Select label_view=label_view default_value="nextjs">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a framework" />
                </SelectTrigger>
                <SelectContent>{frameworks}</SelectContent>
            </Select>
        </Field>
    }
}
