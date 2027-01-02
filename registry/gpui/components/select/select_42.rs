use ndekoui_gpui::icons::{ChevronsUpDownIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::{ControlSize, control_recipe};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
};
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::selected_mark::SelectedMark;

#[derive(Clone, Copy, PartialEq)]
struct Organization {
    value: &'static str,
    label: &'static str,
}

const ORGANIZATIONS: [Organization; 2] = [
    Organization {
        value: "lumen",
        label: "Lumen Labs",
    },
    Organization {
        value: "kivu",
        label: "Kivu Studio",
    },
];

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .text_left()
}
fn trigger_open_look() -> Look {
    Look::new().when_data("popup-open", |look| {
        look.border_color(theme().foreground.opacity(0.3))
    })
}

fn label_of(value: &str) -> &'static str {
    let found = ORGANIZATIONS
        .iter()
        .find(|organization| organization.value == value);
    let Some(organization) = found else {
        return "Pick an organization";
    };
    organization.label
}

pub struct Select42 {
    key: Key,
}

component!(Select42);
ndekoui_gpui::default_new!(Select42);

#[allow(dead_code)]
impl Select42 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select42 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let is_open = use_signal(window, cx, || false);
        let value = use_signal(window, cx, || "lumen");
        let own_trigger_look = cn([
            control_recipe(),
            ControlSize::Default.look(),
            trigger_look(),
            trigger_open_look(),
        ]);
        let current = value();
        let current_label = label_of(current);
        let change_open = {
            let is_open = is_open.clone();
            move |(next, _reason): (bool, OpenChangeReason)| {
                is_open.set(next);
            }
        };
        let start_new_organization = {
            let is_open = is_open.clone();
            move |_: String| {
                is_open.set(false);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(Label::new().r#for(id.clone()).child("Organization"))
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change(change_open)
                    .child(
                        PopoverTrigger::new()
                            .look(own_trigger_look)
                            .id(id.clone())
                            .child(
                                div()
                                    .look(Look::new().flex_1().truncate())
                                    .child(current_label),
                            )
                            .child(
                                ChevronsUpDownIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3p5()
                                        .flex_shrink_0(),
                                ),
                            ),
                    )
                    .child(
                        PopoverContent::new()
                            .look(
                                Look::new()
                                    .using(|look, vars| look.w(vars.px("anchor-width")))
                                    .p_0(),
                            )
                            .align(Align::Start)
                            .child(
                                Command::new()
                                    .child(CommandInput::new().placeholder("Find an organization"))
                                    .child(
                                        CommandList::new()
                                            .child(
                                                CommandEmpty::new()
                                                    .child("No organization matches your search."),
                                            )
                                            .child(CommandGroup::new().children(
                                                ORGANIZATIONS.into_iter().map(|organization| {
                                                    CommandItem::new()
                                                        .key(organization.value)
                                                        .value(organization.label)
                                                        .on_select({
                                                            let is_open = is_open.clone();
                                                            let organization = organization.clone();
                                                            let value = value.clone();
                                                            move |_: String| {
                                                                value.set(organization.value);
                                                                is_open.set(false);
                                                            }
                                                        })
                                                        .child(
                                                            div()
                                                                .look(Look::new().truncate())
                                                                .child(organization.label),
                                                        )
                                                        .when(
                                                            organization.value == current,
                                                            |parent| {
                                                                parent.child(
                                                                    SelectedMark::new()
                                                                        .look(Look::new().ml_auto())
                                                                        .label("Selected"),
                                                                )
                                                            },
                                                        )
                                                }),
                                            ))
                                            .child(CommandSeparator::new().always_render(true))
                                            .child(
                                                CommandGroup::new().force_mount(true).child(
                                                    CommandItem::new()
                                                        .force_mount(true)
                                                        .value("new-organization")
                                                        .on_select(start_new_organization)
                                                        .child(PlusIcon::new())
                                                        .child("New organization"),
                                                ),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
