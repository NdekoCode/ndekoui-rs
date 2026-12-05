use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ListFilterIcon;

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

fn widget_of<ToggleWidget: Fn(&str, bool) + Copy + Send + Sync + 'static>(
    widget: &'static Widget,
    shown_widgets: RwSignal<Vec<String>>,
    toggle_widget: ToggleWidget,
) -> impl IntoView + use<ToggleWidget> {
    let is_checked = move || {
        shown_widgets
            .get()
            .iter()
            .any(|entry| entry == widget.value)
    };
    let checked = Signal::derive(is_checked);
    let text = widget.label;
    view! {
        <Label class="font-normal">
            <Checkbox
                checked=checked
                on_checked_change=move |checked: bool| toggle_widget(widget.value, checked)
            />
            {text}
        </Label>
    }
}

/// Checkboxes to pick widgets, with clear and apply.
#[component]
pub fn Popover01() -> impl IntoView {
    let shown_widgets: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let has_selection = move || !shown_widgets.get().is_empty();
    let toggle_widget = move |value: &str, is_checked: bool| {
        shown_widgets.update(|current| {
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
    let widgets = {
        move || {
            let widgets = WIDGETS
                .iter()
                .map(|entry| widget_of(entry, shown_widgets, toggle_widget));
            widgets.collect_view()
        }
    };
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    let disabled = Signal::derive(move || !has_selection());
    let class_2 = cn(&[&button_variants(ButtonVariant::Default, ButtonSize::Sm)]);
    view! {
        <Popover>
            <PopoverTrigger class=class attr:aria-label="Filter widgets">
                <ListFilterIcon />
            </PopoverTrigger>
            <PopoverContent class="flex w-44 flex-col gap-3 p-3">
                <PopoverTitle class="text-muted-foreground text-xs">"Filters"</PopoverTitle>
                <div class="flex flex-col gap-3">{widgets}</div>
                <div class="flex justify-between gap-2 pt-1">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=clear_widgets
                        disabled=disabled
                        focusable_when_disabled=true
                    >
                        "Clear"
                    </Button>
                    <PopoverClose class=class_2.clone()>"Apply"</PopoverClose>
                </div>
            </PopoverContent>
        </Popover>
    }
}
