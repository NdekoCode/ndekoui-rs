use ndekoui_gpui::icons::ListFilterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

#[derive(Clone)]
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

pub struct Popover01 {
    key: Key,
}

component!(Popover01);
ndekoui_gpui::default_new!(Popover01);

#[allow(dead_code)]
impl Popover01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown_widgets: Signal<Vec<String>> = use_signal(window, cx, Vec::new);
        let has_selection = !shown_widgets().is_empty();
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let disabled = !has_selection;
        let look_2 = button_variants(ButtonVariant::Default, ButtonSize::Sm);
        let toggle_widget = {
            let shown_widgets = shown_widgets.clone();
            move |value: &str, is_checked: bool| {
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
            }
        };
        let clear_widgets = {
            let shown_widgets = shown_widgets.clone();
            move |_| shown_widgets.set(Vec::new())
        };
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(look)
                    .aria_label("Filter widgets")
                    .child(ListFilterIcon::new()),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w(rems(11.0)).flex_col().gap_3().p_3())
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
                            let is_checked =
                                shown_widgets().iter().any(|entry| entry == widget.value);
                            Label::new()
                                .key(widget.value)
                                .look(Look::new().font_weight(FontWeight::NORMAL))
                                .child(Checkbox::new().checked(is_checked).on_checked_change({
                                    let toggle_widget = toggle_widget.clone();
                                    let widget = widget.clone();
                                    move |checked: bool| toggle_widget(widget.value, checked)
                                }))
                                .child(widget.label)
                                .into_any_element()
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
                                    .disabled(disabled)
                                    .focusable_when_disabled(true)
                                    .child("Clear"),
                            )
                            .child(PopoverClose::new().look(look_2).child("Apply")),
                    ),
            )
    }
}
