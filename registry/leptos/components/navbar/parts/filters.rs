use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ListFilterIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

/// A dashboard widget the filters can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Widget {
    value: &'static str,
    label: &'static str,
}

static WIDGETS: [Widget; 4] = [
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

const CONTENT: &str = "flex w-44 flex-col gap-3 p-3";

/// Moves `value` to the end of the shown widgets when checked, drops it
/// otherwise.
fn toggle_widget(shown_widgets: &mut Vec<&'static str>, value: &'static str, is_checked: bool) {
    shown_widgets.retain(|widget| *widget != value);
    if is_checked {
        shown_widgets.push(value);
    }
}

/// One widget with its checkbox.
#[component]
fn WidgetOption(
    widget: &'static Widget,
    shown_widgets: RwSignal<Vec<&'static str>>,
) -> impl IntoView {
    let is_checked =
        Signal::derive(move || shown_widgets.with(|shown| shown.contains(&widget.value)));
    let change_checked = Callback::new(move |checked: bool| {
        shown_widgets.update(|shown| toggle_widget(shown, widget.value, checked));
    });
    view! {
        <Label class="font-normal">
            <Checkbox checked=is_checked on_checked_change=change_checked />
            {widget.label}
        </Label>
    }
}

/// A button that opens the widgets to show, with clear and apply actions.
#[component]
pub fn Filters() -> impl IntoView {
    let shown_widgets = RwSignal::new(Vec::<&'static str>::new());
    let has_no_selection = Signal::derive(move || shown_widgets.with(Vec::is_empty));
    let clear_widgets = move |_: ev::MouseEvent| shown_widgets.set(Vec::new());
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let apply_class = button_variants(ButtonVariant::Default, ButtonSize::Sm);
    let widget_options = move || {
        let widget_options = WIDGETS.iter().map(|widget| {
            view! { <WidgetOption widget=widget shown_widgets=shown_widgets /> }
        });
        widget_options.collect_view()
    };
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class>
                <ListFilterIcon class="text-muted-foreground" />
                "Filters"
            </PopoverTrigger>
            <PopoverContent align=Align::End class=CONTENT>
                <PopoverTitle class="text-muted-foreground text-xs">"Filters"</PopoverTitle>
                <div class="flex flex-col gap-3">{widget_options}</div>
                <div class="flex justify-between gap-2 pt-1">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=clear_widgets
                        disabled=has_no_selection
                        focusable_when_disabled=true
                    >
                        "Clear"
                    </Button>
                    <PopoverClose class=apply_class.clone()>"Apply"</PopoverClose>
                </div>
            </PopoverContent>
        </Popover>
    }
}
