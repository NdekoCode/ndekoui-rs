use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

pub struct Input26 {
    key: Key,
}

component!(Input26);
ndekoui_gpui::default_new!(Input26);

#[allow(dead_code)]
impl Input26 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input26 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Search"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8().pr_8())
                            .r#type("search")
                            .placeholder("Search projects"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .flex()
                                    .w_8()
                                    .items_center()
                                    .justify_center()
                                    .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                            )
                            .child(SearchIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        html::button()
                            .look(field_button_look())
                            .r#type("submit")
                            .aria_label("Search")
                            .child(ArrowRightIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}
