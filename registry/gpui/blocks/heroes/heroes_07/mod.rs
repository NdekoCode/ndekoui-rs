pub mod data;
pub mod orbit;
pub mod prompt_box;

use gpui::Role;
use ndekoui_gpui::paint::Edge;
use ndekoui_gpui::prelude::*;

use crate::components::ui::wash::Wash;

use self::data::{HERO, apps};
use self::orbit::Orbit;
use self::prompt_box::PromptBox;

fn stage_look() -> Look {
    let clear = relative(0.0);
    let full = relative(0.16);
    Look::new()
        .container()
        .relative()
        .mt_10()
        .h(rems(22.0))
        .w_full()
        .max_w(rems(48.0))
        .overflow_hidden()
        .mask_fade(Edge::Top, clear, full)
        .mask_fade(Edge::Bottom, clear, full)
        .at_container(px(672.0), |look| look.h(rems(28.0)))
}

fn spoken_apps_of(names: &[&str]) -> String {
    let Some((last, others)) = names.split_last() else {
        return String::new();
    };
    let listed = others.join(", ");
    format!("{listed} and {last}")
}

fn copy_block() -> impl IntoElement {
    let app_names = apps().iter().map(|app| app.name).collect::<Vec<&str>>();
    let spoken_apps = spoken_apps_of(&app_names);
    div()
        .look(
            Look::new()
                .flex()
                .max_w(rems(48.0))
                .flex_col()
                .items_center()
                .gap_5()
                .text_center(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().primary_ink)
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(HERO.eyebrow),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_size(rems(2.25))
                        .line_height(rems(2.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .balance()
                        .at_container(px(672.0), |look| {
                            look.text_size(rems(3.0)).line_height(relative(1.0))
                        }),
                )
                .role(Role::Heading)
                .child(HERO.title),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .max_w(rems(36.0))
                        .text_base()
                        .line_height(rems(1.5)),
                )
                .child(HERO.description),
        )
        .child(
            div()
                .look(Look::new().sr_only())
                .child(format!("Works with {spoken_apps}")),
        )
}

pub struct Heroes07 {
    key: Key,
}

component!(Heroes07);
ndekoui_gpui::default_new!(Heroes07);

impl Heroes07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let column = Look::new()
            .mx_auto()
            .flex()
            .max_w(rems(72.0))
            .flex_col()
            .items_center()
            .px_4()
            .py_16()
            .at_container(px(672.0), |look| look.px_6().py_24());
        let middle = Look::new()
            .relative()
            .z(10)
            .flex()
            .h_full()
            .items_center()
            .justify_center()
            .px_4();
        div().look(Look::new().container()).child(
            div()
                .look(Look::new().relative().overflow_x_clip())
                .child(Wash::new().look(Look::new().h(rems(28.0))))
                .child(
                    div().look(column).child(copy_block()).child(
                        div()
                            .look(stage_look())
                            .child(Orbit::new())
                            .child(div().look(middle).child(PromptBox::new())),
                    ),
                ),
        )
    }
}
