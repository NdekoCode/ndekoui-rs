use ndekoui_gpui::icons::ListFilterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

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

fn content_look() -> Look {
    Look::new().flex().w(rems(11.0)).flex_col().gap_3().p_3()
}

fn toggle_widget(shown_widgets: &mut Vec<&'static str>, value: &'static str, is_checked: bool) {
    shown_widgets.retain(|widget| *widget != value);
    if is_checked {
        shown_widgets.push(value);
    }
}

struct WidgetOption {
    key: Key,
    widget: &'static Widget,
    shown_widgets: Signal<Vec<&'static str>>,
}

component!(WidgetOption);

impl WidgetOption {
    #[track_caller]
    pub fn new(widget: &'static Widget, shown_widgets: Signal<Vec<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            widget,
            shown_widgets,
        }
    }
}

impl RenderOnce for WidgetOption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            widget,
            shown_widgets,
            ..
        } = self;

        let shown_widgets = shown_widgets;
        let is_checked = shown_widgets.read().contains(&widget.value);
        let change_checked = {
            let widget = widget.clone();
            move |checked: bool| {
                shown_widgets.with_mut(|shown| toggle_widget(shown, widget.value, checked));
            }
        };
        Label::new()
            .look(Look::new().font_weight(FontWeight::NORMAL))
            .child(
                Checkbox::new()
                    .checked(is_checked)
                    .on_checked_change(change_checked),
            )
            .child(widget.label)
    }
}

pub struct Filters {
    key: Key,
}

component!(Filters);
ndekoui_gpui::default_new!(Filters);

#[allow(dead_code)]
impl Filters {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Filters {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown_widgets = use_signal(window, cx, Vec::<&'static str>::new);
        let has_no_selection = shown_widgets.read().is_empty();
        let clear_widgets = {
            let shown_widgets = shown_widgets.clone();
            move |_| shown_widgets.set(Vec::new())
        };
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let apply_look = button_variants(ButtonVariant::Default, ButtonSize::Sm);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .child(
                        ListFilterIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground)),
                    )
                    .child("Filters"),
            )
            .child(
                PopoverContent::new()
                    .look(content_look())
                    .align(Align::End)
                    .child(
                        PopoverTitle::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Filters"),
                    )
                    .child(div().look(Look::new().flex().flex_col().gap_3()).children(
                        WIDGETS.iter().map(|widget| {
                            WidgetOption::new(widget, shown_widgets).key(widget.value)
                        }),
                    ))
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().gap_2().pt_1())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(clear_widgets)
                                    .disabled(has_no_selection)
                                    .focusable_when_disabled(true)
                                    .child("Clear"),
                            )
                            .child(PopoverClose::new().look(apply_look).child("Apply")),
                    ),
            )
    }
}
