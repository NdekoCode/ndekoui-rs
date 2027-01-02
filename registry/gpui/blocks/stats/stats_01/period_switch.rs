use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{PERIODS, PeriodId, period_id_of, period_of};

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn item_look() -> Look {
    Look::new()
        .h_7()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn item_look_of(pressed: Option<PeriodId>, period: PeriodId) -> Look {
    let is_pressed = pressed == Some(period);
    cn([item_look(), pressed_quiet_of(is_pressed)])
}

pub struct PeriodSwitch {
    key: Key,
    value: PeriodId,
    pressed: Option<PeriodId>,
    on_value_change: EventHandler<PeriodId>,
}

component!(PeriodSwitch);

#[allow(dead_code)]
impl PeriodSwitch {
    #[track_caller]
    pub fn new(value: PeriodId) -> Self {
        Self {
            key: Key::here(),
            value,
            pressed: None,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: PeriodId) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(PeriodId) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for PeriodSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            pressed,
            on_value_change,
            ..
        } = self;

        let shown = period_of(value);
        let pressed_values = vec![shown.value.to_string()];
        let change = move |next_values: Vec<String>| {
            let Some(next_value) = next_values.first() else {
                return;
            };
            let Some(period) = period_id_of(next_value) else {
                return;
            };
            on_value_change.call(period);
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .rounded(theme().radius_lg)
                    .p_0p5(),
            )
            .aria_label("Period of the figures")
            .value(pressed_values)
            .on_value_change(change)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb_look())
            .children(PERIODS.iter().map(|period| {
                ToggleGroupItem::new()
                    .key(period.value)
                    .look(item_look_of(pressed, period.id))
                    .value(period.value)
                    .child(period.label)
            }))
    }
}
