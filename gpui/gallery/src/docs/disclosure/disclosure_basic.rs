use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::disclosure::{Disclosure, DisclosureContent, DisclosureTrigger};

const CHANGES: [&str; 3] = [
    "Recurring tasks on every board",
    "Calendar sync for shared boards",
    "Search inside attachments",
];

fn bullet_look() -> Look {
    Look::new()
        .absolute()
        .left(px(2.0))
        .using(|look, vars| look.top(vars.lh(0.5) - px(2.5)))
        .size(px(5.0))
        .rounded_full()
        .bg(theme().muted_foreground)
}

fn change_line(change: &'static str) -> AnyElement {
    div()
        .id(change)
        .look(Look::new().relative().pl_4())
        .role(Role::ListItem)
        .child(div().look(bullet_look()))
        .child(change)
        .into_any_element()
}

pub struct DisclosureBasic {
    key: Key,
}

component!(DisclosureBasic);
ndekoui_gpui::default_new!(DisclosureBasic);

#[allow(dead_code)]
impl DisclosureBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DisclosureBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Disclosure::new()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w(px(330.0))
                    .rounded(theme().radius_xl)
                    .px_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                DisclosureTrigger::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .w_full()
                            .py_2p5()
                            .text_left()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Release notes, version 2.4"),
            )
            .child(
                DisclosureContent::new().child(
                    div().look(Look::new().overflow_hidden().pb_3()).child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pt_1()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                html::inline()
                                    .child("Version 2.4 shipped on 14 March for every workspace. ")
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new().font_weight(FontWeight::BOLD),
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            ]))
                                            .child("Nothing to install"),
                                    )
                                    .child(": the desktop app updates on its next launch."),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .mt_2()
                                            .flex()
                                            .flex_col()
                                            .gap_y_1()
                                            .rounded(theme().radius_lg)
                                            .p_2p5(),
                                    )
                                    .role(Role::List)
                                    .children(CHANGES.into_iter().map(change_line)),
                            ),
                    ),
                ),
            )
    }
}
