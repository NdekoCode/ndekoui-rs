use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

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

fn mark_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

struct Provider {
    value: &'static str,
    label: &'static str,
    note: &'static str,
    description: &'static str,
    mark: fn() -> AnyElement,
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        value: "supabase",
        label: "Supabase",
        note: "Hosted",
        description: "Postgres with auth and storage, managed for you.",
        mark: supabase_mark_view,
    },
    Provider {
        value: "prisma",
        label: "Prisma",
        note: "Bring your database",
        description: "A typed client on top of the database you already run.",
        mark: prisma_mark_view,
    },
];

fn supabase_mark_view() -> AnyElement {
    SupabaseMark::new().into_any_element()
}

fn prisma_mark_view() -> AnyElement {
    PrismaMark::new().into_any_element()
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
            .look(mark_tile_look())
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

struct PrismaMark {
    key: Key,
}

component!(PrismaMark);

impl PrismaMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PrismaMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(mark_tile_look())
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
                                "M8.004 19.728a.996.996 0 0 1-.008-1.054l7.478-12.199a.996.996 0 0 1 1.753.104l6.832 14.82a.996.996 0 0 1-.618 1.37l-10.627 3.189a.996.996 0 0 1-1.128-.42l-3.682-5.81Zm8.333-9.686a.373.373 0 0 1 .709-.074l4.712 10.904a.374.374 0 0 1-.236.506L14.18 23.57a.373.373 0 0 1-.473-.431l2.63-13.097Z",
                            )
                            .attribute("fill-rule", "evenodd")
                            .attribute("clip-rule", "evenodd"),
                    ),
            )
    }
}

pub struct Radio10 {
    key: Key,
}

component!(Radio10);
ndekoui_gpui::default_new!(Radio10);

#[allow(dead_code)]
impl Radio10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().w_full().gap_2())
            .default_value("supabase")
            .aria_label("Database provider")
            .children(PROVIDERS.iter().map(|provider| {
                let item_id = format!("{id}-{}", provider.value);
                div()
                    .id(provider.value)
                    .look(choice_card_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                            .value(provider.value)
                            .id(item_id.clone()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_grow_1().items_center().gap_3())
                            .child((provider.mark)())
                            .child(
                                div()
                                    .look(Look::new().grid().flex_grow_1().gap_1p5())
                                    .child(
                                        Label::new().r#for(item_id).child(provider.label).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(relative(1.0))
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child(format!("({})", provider.note)),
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
                                            .child(provider.description),
                                    ),
                            ),
                    )
                    .into_any_element()
            }))
    }
}
