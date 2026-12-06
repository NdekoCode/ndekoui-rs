use dioxus::prelude::*;
use ndekoui_dioxus::icons::{IconProps, ReactBrandIcon};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const MARK_CLASS: &str = "text-muted-foreground size-4 shrink-0";

struct Framework {
    value: &'static str,
    name: &'static str,
    mark: fn() -> Element,
}

impl PartialEq for Framework {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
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

fn react_mark() -> Element {
    ReactBrandIcon(IconProps {
        class: Some(MARK_CLASS.to_string()),
        ..Default::default()
    })
}

fn nextjs_mark() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: MARK_CLASS,
            circle { "cx": "12", "cy": "12", "r": "9" }
            path { "d": "M9 15.5v-7l7.5 10" }
            path { "d": "M15 8.5v4.5" }
        }
    }
}

fn gatsby_mark() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: MARK_CLASS,
            circle { "cx": "12", "cy": "12", "r": "9" }
            path { "d": "M3.5 13.5 10.5 20.5" }
            path { "d": "M6 6.5 17.5 18" }
            path { "d": "M13 12h8" }
        }
    }
}

#[component]
fn FrameworkName(framework: &'static Framework) -> Element {
    let mark = (framework.mark)();
    rsx! {
        span { class: "flex min-w-0 items-center gap-2",
            {mark}
            span { class: "truncate", "{framework.name}" }
        }
    }
}

/// The name the trigger shows for a value, with its mark, or the value
/// itself when no row holds it.
fn draw_framework_label(value: String) -> Element {
    let found = FRAMEWORKS.iter().find(|framework| framework.value == value);
    let Some(framework) = found else {
        return rsx! { "{value}" };
    };
    rsx! {
        FrameworkName { framework }
    }
}

/// Frameworks with their marks, Next.js picked by default.
#[component]
pub fn Select35() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Framework" }
            Select { label_view: draw_framework_label, default_value: "nextjs",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a framework" }
                }
                SelectContent {
                    for framework in FRAMEWORKS.iter() {
                        SelectItem {
                            key: "{framework.value}",
                            value: "{framework.value}",
                            label: "{framework.name}",
                            FrameworkName { framework }
                        }
                    }
                }
            }
        }
    }
}
