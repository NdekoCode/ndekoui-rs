use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ListFilterIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

struct Widget {
    value: &'static str,
    label: &'static str,
}

const WIDGETS: [Widget; 4] = [
    Widget {
        value: "real-time",
        label: "Real time",
    },
    Widget {
        value: "top-channels",
        label: "Top channels",
    },
    Widget {
        value: "last-orders",
        label: "Last orders",
    },
    Widget {
        value: "total-spent",
        label: "Total spent",
    },
];

/// Checkboxes to pick widgets, with clear and apply.
#[component]
pub fn Popover01() -> Element {
    let mut shown_widgets: Signal<Vec<String>> = use_signal(Vec::new);
    let has_selection = !shown_widgets().is_empty();
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    let disabled = !has_selection;
    let class_2 = cn(&[&button_variants(ButtonVariant::Default, ButtonSize::Sm)]);
    let mut toggle_widget = move |value: &str, is_checked: bool| {
        shown_widgets.with_mut(|current| {
            let others = (*current)
                .iter()
                .filter(|widget| **widget != value)
                .cloned()
                .collect::<Vec<String>>();
            if is_checked {
                *current = [others, vec![value.to_string()]].concat();
                return;
            }
            *current = others;
        });
    };
    let clear_widgets = move |_| shown_widgets.set(Vec::new());
    rsx! {
        Popover {
            PopoverTrigger { class, aria_label: "Filter widgets", ListFilterIcon {
            } }
            PopoverContent { class: "flex w-44 flex-col gap-3 p-3",
                PopoverTitle { class: "text-muted-foreground text-xs", "Filters" }
                div { class: "flex flex-col gap-3",
                    {
                        WIDGETS
                            .iter()
                            .map(|widget| {
                                let is_checked = shown_widgets()
                                    .iter()
                                    .any(|entry| entry == widget.value);
                                rsx! {
                                    Label { key: "{widget.value}", class: "font-normal",
                                        Checkbox {
                                            checked: is_checked,
                                            on_checked_change: move |checked: bool| toggle_widget(widget.value, checked),
                                        }
                                        "{widget.label}"
                                    }
                                }
                            })
                    }
                }
                div { class: "flex justify-between gap-2 pt-1",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: clear_widgets,
                        disabled,
                        focusable_when_disabled: true,
                        "Clear"
                    }
                    PopoverClose { class: class_2, "Apply" }
                }
            }
        }
    }
}
