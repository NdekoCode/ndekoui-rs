use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{FACTS, FactId, HERO};

fn picked_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn fact_item_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .h_auto()
        .flex_col()
        .items_start()
        .justify_start()
        .gap_1()
        .rounded(theme().radius_xl)
        .px_4()
        .py_3p5()
        .text_left()
        .whitespace_normal()
}

fn is_fact_id(value: FactId) -> bool {
    FACTS.iter().any(|fact| fact.id == value)
}

fn fact_id_text(fact_id: FactId) -> &'static str {
    match fact_id {
        FactId::Laptops => "laptops",
        FactId::Hourly => "hourly",
        FactId::Restore => "restore",
    }
}

fn fact_id_from_text(text: &str) -> Option<FactId> {
    match text {
        "laptops" => Some(FactId::Laptops),
        "hourly" => Some(FactId::Hourly),
        "restore" => Some(FactId::Restore),
        _ => None,
    }
}

pub struct FactPicker {
    key: Key,
    picked: FactId,
    pressed: Option<FactId>,
    on_pick: EventHandler<FactId>,
}

component!(FactPicker);

#[allow(dead_code)]
impl FactPicker {
    #[track_caller]
    pub fn new(picked: FactId) -> Self {
        Self {
            key: Key::here(),
            picked,
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: FactId) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(FactId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for FactPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            picked,
            pressed,
            on_pick,
            ..
        } = self;

        let picked_values = vec![fact_id_text(picked).to_string()];
        let change = move |values: Vec<String>| {
            let next = values.first().cloned().unwrap_or_default();
            let next = fact_id_from_text(&next).filter(|next| is_fact_id(*next));
            if let Some(next) = next {
                on_pick.call(next);
            }
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .items_stretch()
                    .gap_2()
                    .at_container(px(768.0), |look| look.grid_cols(3)),
            )
            .aria_label(HERO.facts_label)
            .value(picked_values)
            .on_value_change(change)
            .travel(true)
            .indicator_look(picked_card_look())
            .children(FACTS.iter().map(|fact| {
                ToggleGroupItem::new()
                    .key(fact_id_text(fact.id))
                    .look(cn([
                        fact_item_look(),
                        pressed_quiet_of(pressed == Some(fact.id)),
                    ]))
                    .value(fact_id_text(fact.id))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(fact.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(fact.detail),
                    )
            }))
    }
}
