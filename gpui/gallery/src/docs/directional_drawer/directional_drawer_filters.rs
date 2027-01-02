use gpui::Role;
use ndekoui_gpui::icons::FilterIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerClose, DirectionalDrawerContent,
    DirectionalDrawerDescription, DirectionalDrawerFooter, DirectionalDrawerHeader,
    DirectionalDrawerTitle, DirectionalDrawerTrigger, DrawerSide,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

#[derive(Clone)]
struct Status {
    id: &'static str,
    name: &'static str,
    count: u32,
}

const STATUSES: [Status; 4] = [
    Status {
        id: "backlog",
        name: "Backlog",
        count: 18,
    },
    Status {
        id: "progress",
        name: "In progress",
        count: 7,
    },
    Status {
        id: "review",
        name: "In review",
        count: 1,
    },
    Status {
        id: "done",
        name: "Done",
        count: 42,
    },
];

fn issues_label(count: u32) -> String {
    if count == 1 {
        return "Show 1 issue".to_string();
    }
    format!("Show {count} issues")
}

fn total_of(selected: &[&str]) -> u32 {
    let shown = STATUSES
        .iter()
        .filter(|status| selected.contains(&status.id));
    shown.map(|status| status.count).sum()
}

pub struct DirectionalDrawerFilters {
    key: Key,
}

component!(DirectionalDrawerFilters);
ndekoui_gpui::default_new!(DirectionalDrawerFilters);

#[allow(dead_code)]
impl DirectionalDrawerFilters {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DirectionalDrawerFilters {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected = use_signal(window, cx, || vec!["progress", "review"]);
        let label = issues_label(total_of(&selected.read()));
        let set_status = move |id: &'static str, is_checked: bool| {
            let mut selected = selected.write();
            selected.retain(|known| *known != id);
            if is_checked {
                selected.push(id);
            }
        };
        DirectionalDrawer::new()
            .child(
                DirectionalDrawerTrigger::new()
                    .look(button_variants(
                        ButtonVariant::Outline,
                        ButtonSize::default(),
                    ))
                    .child(FilterIcon::new())
                    .child("Filters"),
            )
            .child(
                DirectionalDrawerContent::new()
                    .side(DrawerSide::Right)
                    .child(
                        DirectionalDrawerHeader::new()
                            .child(DirectionalDrawerTitle::new().child("Filters"))
                            .child(
                                DirectionalDrawerDescription::new()
                                    .child("Choose which issues the board shows"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::Group)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            // The gap of the group does not count under a legend.
                                            .mb(rems(-0.25))
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Status"),
                            )
                            .children(STATUSES.into_iter().map(|status| {
                                div()
                                    .id(status.id)
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(
                                        Checkbox::new()
                                            .id(format!("status-{}", status.id))
                                            .checked(selected.read().contains(&status.id))
                                            .on_checked_change(move |checked| {
                                                set_status(status.id, checked)
                                            }),
                                    )
                                    .child(
                                        Label::new()
                                            .look(Look::new().flex_1())
                                            .r#for(format!("status-{}", status.id))
                                            .child(status.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(status.count.to_string()),
                                    )
                            })),
                    )
                    .child(
                        DirectionalDrawerFooter::new()
                            .child(
                                DirectionalDrawerClose::new()
                                    .look(button_variants(
                                        ButtonVariant::default(),
                                        ButtonSize::default(),
                                    ))
                                    .child(label),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move |_| selected.set(Vec::new()))
                                    .child("Clear filters"),
                            ),
                    ),
            )
    }
}
