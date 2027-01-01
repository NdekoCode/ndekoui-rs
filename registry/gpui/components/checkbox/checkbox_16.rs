use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

fn choice_card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_start()
        .gap_2()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
}

struct SupabaseMark {
    key: Key,
}

component!(SupabaseMark);

impl SupabaseMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SupabaseMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().foreground)
                    .flex()
                    .size_8()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_lg),
            )
            .data("aria-hidden", true)
            .child(
                paint::vector_in("6 6 20 20")
                    .look(
                        cn([
                            Look::new().using(|look, vars| look.fill(vars.current())),
                            Look::new().h(px(18.0)),
                            Look::new().w(px(18.0)),
                        ]),
                    )
                    .shape(
                        paint::path(
                                "M17.63 25.52c-.506.637-1.533.287-1.545-.526l-.178-11.903h8.003c1.45 0 2.259 1.674 1.357 2.81l-7.637 9.618Z",
                            )
                            .attribute("fill-opacity", "0.55"),
                    )
                    .shape(
                        paint::path(
                            "M14.375 6.367c.506-.638 1.532-.289 1.544.525l.078 11.903H8.094c-1.45 0-2.258-1.674-1.357-2.81l7.638-9.618Z",
                        ),
                    ),
            )
    }
}

pub struct Checkbox16 {
    key: Key,
}

component!(Checkbox16);
ndekoui_gpui::default_new!(Checkbox16);

#[allow(dead_code)]
impl Checkbox16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(choice_card_look())
            .child(
                Checkbox::new()
                    .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                    .id(id.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_grow_1().items_center().gap_3())
                    .child(SupabaseMark::new())
                    .child(
                        div()
                            .look(Look::new().grid().gap_1p5())
                            .child(
                                Label::new().r#for(id).child("Supabase").child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(relative(1.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("(Database)"),
                                ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Add Postgres, auth and storage to the new project."),
                            ),
                    ),
            )
    }
}
