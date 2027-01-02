use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{TOPICS, Topic};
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

fn topic_of(value: &str) -> Option<&'static str> {
    let topic = TOPICS.iter().find(|candidate| candidate.id == value);
    topic.map(|topic| topic.id)
}

fn empty_dim_of(count: usize) -> Look {
    if count == 0 {
        return Look::new().opacity(0.5);
    }
    Look::new()
}

fn topic_item_of(item: &'static Topic, count: usize, pressed: Option<&'static str>) -> AnyElement {
    let is_pressed = is_pressed_on(pressed, "topic-", item.id);
    let pressed_look = pressed_quiet_of(is_pressed);
    let look = cn([item_look(), pressed_look]);
    let dim = empty_dim_of(count);
    let count_look = cn([Look::new().text_color(theme().muted_foreground), dim]);
    let value = count as f64;
    ToggleGroupItem::new()
        .key(item.id)
        .look(look)
        .value(item.id)
        .child(item.label)
        .child(MotionNumber::new().look(count_look).value(value))
        .into_any_element()
}

pub struct TopicChips {
    key: Key,
    topic: &'static str,
    counts: Vec<usize>,
    pressed: Option<&'static str>,
    on_pick: EventHandler<&'static str>,
}

component!(TopicChips);

#[allow(dead_code)]
impl TopicChips {
    #[track_caller]
    pub fn new(counts: Vec<usize>) -> Self {
        Self {
            key: Key::here(),
            topic: "",
            counts,
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn topic(mut self, topic: &'static str) -> Self {
        self.topic = topic;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for TopicChips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            topic,
            counts,
            pressed,
            on_pick,
            ..
        } = self;

        let pressed_values = vec![topic.to_string()];
        let change_topic = move |next_values: Vec<String>| {
            let Some(next) = next_values.first() else {
                return;
            };
            let Some(picked) = topic_of(next) else {
                return;
            };
            on_pick.call(picked);
        };
        let items = TOPICS.iter().zip(counts);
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
                    .aria_label("Topics")
                    .value(pressed_values)
                    .on_value_change(change_topic)
                    .travel(true)
                    .size(ToggleSize::Sm)
                    .indicator_look(thumb_look())
                    .children(items.map(|(item, count)| topic_item_of(item, count, pressed))),
            )
    }
}
