use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{FILTERS, TypeFilter, filter_key_of};
use super::groups::count_of_kind;
use super::session::is_pressed_on;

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
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn filter_of(value: &str) -> Option<TypeFilter> {
    let filter = FILTERS
        .iter()
        .find(|candidate| filter_key_of(candidate.id) == value);
    filter.map(|filter| filter.id)
}

fn item_look_of(filter: TypeFilter, pressed: Option<&str>) -> Look {
    let key = filter_key_of(filter);
    let is_pressed = is_pressed_on(pressed, "filter-", key);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([item_look(), pressed_look])
}

pub struct TypeFilters {
    key: Key,
    filter: TypeFilter,
    pressed: Option<&'static str>,
    on_pick: EventHandler<TypeFilter>,
}

component!(TypeFilters);

#[allow(dead_code)]
impl TypeFilters {
    #[track_caller]
    pub fn new(filter: TypeFilter) -> Self {
        Self {
            key: Key::here(),
            filter,
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(TypeFilter) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for TypeFilters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            filter,
            pressed,
            on_pick,
            ..
        } = self;

        let key = filter_key_of(filter);
        let pressed_values = vec![key.to_string()];
        let change_filter = move |next_values: Vec<String>| {
            let Some(next) = next_values.first() else {
                return;
            };
            let Some(picked) = filter_of(next) else {
                return;
            };
            on_pick.call(picked);
        };
        div()
            .look(
                Look::new()
                    .relative()
                    .mx_neg_4()
                    .overflow_x_scroll()
                    .px_4()
                    .at_container(px(672.0), |look| look.mx_0().px_0()),
            )
            .child(
                ToggleGroup::new()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .rounded(theme().radius_lg)
                            .p_0p5(),
                    )
                    .aria_label("Kind of change")
                    .value(pressed_values)
                    .on_value_change(change_filter)
                    .travel(true)
                    .size(ToggleSize::Sm)
                    .indicator_look(thumb_look())
                    .children(FILTERS.iter().map(|item| {
                        ToggleGroupItem::new()
                            .key(filter_key_of(item.id))
                            .look(item_look_of(item.id, pressed))
                            .value(filter_key_of(item.id))
                            .child(item.label)
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(count_of_kind(item.id).to_string()),
                            )
                    })),
            )
    }
}
