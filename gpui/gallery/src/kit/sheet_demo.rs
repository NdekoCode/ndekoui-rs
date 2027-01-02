use ndekoui_gpui::icons::FilterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger,
};

#[derive(Clone)]
struct Filter {
    label: &'static str,
    is_checked: bool,
}

const FILTERS: [Filter; 3] = [
    Filter {
        label: "Assigned to me",
        is_checked: true,
    },
    Filter {
        label: "Has a due date",
        is_checked: false,
    },
    Filter {
        label: "Blocked",
        is_checked: false,
    },
];

pub struct SheetDemo {
    key: Key,
}

component!(SheetDemo);
ndekoui_gpui::default_new!(SheetDemo);

#[allow(dead_code)]
impl SheetDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SheetDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Sheet::new()
            .child(
                SheetTrigger::new()
                    .look(trigger_look)
                    .child(FilterIcon::new())
                    .child("Filters"),
            )
            .child(
                SheetContent::new()
                    .child(
                        SheetHeader::new()
                            .child(SheetTitle::new().child("Filters"))
                            .child(
                                SheetDescription::new().child("Applied as soon as you pick them."),
                            ),
                    )
                    .child(div().look(Look::new().flex().flex_col().gap_3()).children(
                        FILTERS.iter().map(|filter| {
                            Label::new()
                                .key(filter.label)
                                .child(Checkbox::new().default_checked(filter.is_checked))
                                .child(filter.label)
                        }),
                    ))
                    .child(
                        SheetFooter::new().child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .child("Clear filters"),
                        ),
                    ),
            )
    }
}
