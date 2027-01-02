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
        .h_6()
        .w_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
}

struct SavedCard {
    value: &'static str,
    label: &'static str,
    note: &'static str,
    description: &'static str,
    mark: fn() -> AnyElement,
}

const SAVED_CARDS: [SavedCard; 2] = [
    SavedCard {
        value: "mastercard",
        label: "Mastercard ending in 8821",
        note: "Expires 09/28",
        description: "Used for the last three invoices.",
        mark: mastercard_mark_view,
    },
    SavedCard {
        value: "visa",
        label: "Visa ending in 4242",
        note: "Expires 04/29",
        description: "Added by Amara Okafor in March.",
        mark: visa_mark_view,
    },
];

fn mastercard_mark_view() -> AnyElement {
    MastercardMark::new().into_any_element()
}

fn visa_mark_view() -> AnyElement {
    VisaMark::new().into_any_element()
}

struct MastercardMark {
    key: Key,
}

component!(MastercardMark);

impl MastercardMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MastercardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(mark_tile_look())
            .data("aria-hidden", true)
            .child(
                paint::vector(24.0, 15.0)
                    .look(cn([
                        Look::new().using(|look, vars| look.fill(vars.current())),
                        Look::new().h(px(12.5)),
                        Look::new().w(px(20.0)),
                    ]))
                    .shape(paint::circle(7.5, 7.5, 7.5).attribute("fill-opacity", "0.85"))
                    .shape(paint::circle(16.5, 7.5, 7.5).attribute("fill-opacity", "0.45")),
            )
    }
}

struct VisaMark {
    key: Key,
}

component!(VisaMark);

impl VisaMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VisaMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(mark_tile_look())
            .data("aria-hidden", true)
            .child(
                paint::vector_in("4 7.5 24 9")
                    .look(
                        cn([
                            Look::new().using(|look, vars| look.fill(vars.current())),
                            Look::new().h(px(9.0)),
                            Look::new().w(px(24.0)),
                        ]),
                    )
                    .shape(
                        paint::path("m15.884 8.262-1.604 7.496h-1.94l1.604-7.496h1.94Z"),
                    )
                    .shape(
                        paint::path(
                                "M26.207 15.758H28l-1.567-7.496H24.78a.882.882 0 0 0-.826.55l-2.91 6.946h2.037l.404-1.12h2.488l.235 1.12Zm-2.165-2.656 1.021-2.815.587 2.815h-1.608Z",
                            )
                            .attribute("fill-rule", "evenodd")
                            .attribute("clip-rule", "evenodd"),
                    )
                    .shape(
                        paint::path(
                            "M21.144 13.31c.005-1.183-.975-1.698-1.76-2.11-.526-.276-.964-.506-.957-.861.007-.27.263-.555.823-.628.277-.036 1.044-.065 1.913.335l.34-1.59a5.23 5.23 0 0 0-1.815-.331c-1.917 0-3.265 1.018-3.276 2.477-.013 1.08.963 1.681 1.697 2.04.756.368 1.01.604 1.006.932-.005.503-.604.726-1.16.734-.945.015-1.506-.247-1.95-.454l-.042-.02-.352 1.643c.454.208 1.29.39 2.156.398 2.038 0 3.371-1.006 3.377-2.565ZM13.112 8.262 9.97 15.758H7.92L6.374 9.775c-.094-.368-.175-.503-.46-.658-.467-.253-1.237-.49-1.914-.638l.046-.217h3.3c.42 0 .798.28.894.763l.817 4.338 2.018-5.101h2.037Z",
                        ),
                    ),
            )
    }
}

pub struct Radio09 {
    key: Key,
}

component!(Radio09);
ndekoui_gpui::default_new!(Radio09);

#[allow(dead_code)]
impl Radio09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().w_full().gap_2())
            .default_value("mastercard")
            .aria_label("Payment card")
            .children(SAVED_CARDS.iter().map(|card| {
                let item_id = format!("{id}-{}", card.value);
                div()
                    .id(card.value)
                    .look(choice_card_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                            .value(card.value)
                            .id(item_id.clone()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_grow_1().items_start().gap_3())
                            .child((card.mark)())
                            .child(
                                div()
                                    .look(Look::new().grid().flex_grow_1().gap_1p5())
                                    .child(
                                        Label::new().r#for(item_id).child(card.label).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(relative(1.0))
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child(format!("({})", card.note)),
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
                                            .child(card.description),
                                    ),
                            ),
                    )
                    .into_any_element()
            }))
    }
}
