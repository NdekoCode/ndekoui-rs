use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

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

pub type Segment = (&'static str, &'static str);

fn picked_of(segments: &[Segment], next_values: &[String]) -> Option<&'static str> {
    let next_value = next_values.first()?;
    let segment = segments
        .iter()
        .find(|candidate| candidate.0 == next_value.as_str())?;
    Some(segment.0)
}

pub struct Segments {
    key: Key,
    value: &'static str,
    segments: &'static [Segment],
    on_value_change: EventHandler<&'static str>,
    label: &'static str,
    look: Option<Look>,
}

component!(Segments);

#[allow(dead_code)]
impl Segments {
    #[track_caller]
    pub fn new(segments: &'static [Segment]) -> Self {
        Self {
            key: Key::here(),
            value: "",
            segments,
            on_value_change: Callback::new(|_| {}),
            label: "",
            look: None,
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Segments {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            segments,
            on_value_change,
            label,
            look,
            ..
        } = self;

        let pressed_values = vec![value.to_string()];
        let change_value = {
            let segments = segments;
            move |next_values: Vec<String>| {
                let Some(picked) = picked_of(segments, &next_values) else {
                    return;
                };
                on_value_change.call(picked);
            }
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .bg(theme().foreground.opacity(0.05))
                .rounded(theme().radius_lg)
                .p_0p5(),
            caller_looks,
        ]);
        ToggleGroup::new()
            .look(looks)
            .aria_label(label)
            .value(pressed_values)
            .on_value_change(change_value)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb_look())
            .children(
                segments
                    .iter()
                    .copied()
                    .map(|(segment_value, segment_label)| {
                        ToggleGroupItem::new()
                            .key(segment_value)
                            .look(
                                Look::new()
                                    .h_6()
                                    .flex_1()
                                    .rounded(theme().radius_md)
                                    .px_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .value(segment_value)
                            .child(segment_label)
                    }),
            )
    }
}
