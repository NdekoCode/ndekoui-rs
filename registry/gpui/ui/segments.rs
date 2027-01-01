use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

fn thumb() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0));
    Look::new()
        .bg(theme.card)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.1))
        .dark(move |look| look.bg(ink.opacity(0.09)).ring_color(ink.opacity(0.15)))
}

fn segments() -> Look {
    let theme = theme();
    Look::new()
        .rounded(theme.radius_lg)
        .bg(theme.foreground.opacity(0.05))
        .p_0p5()
}

fn segment() -> Look {
    Look::new()
        .h_6()
        .flex_auto()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub value: String,
    pub label: String,
    pub is_disabled: bool,
}

impl Segment {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            is_disabled: false,
        }
    }
}

pub struct Segments {
    key: Key,
    value: SharedString,
    segments: Vec<Segment>,
    on_value_change: Option<EventHandler<String>>,
    label: SharedString,
    look: Look,
    item_look: Look,
}

component!(Segments);

impl Segments {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: SharedString::default(),
            segments: Vec::new(),
            on_value_change: None,
            label: SharedString::default(),
            look: Look::new(),
            item_look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn segments(mut self, segments: Vec<Segment>) -> Self {
        self.segments = segments;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    #[allow(dead_code, reason = "only some of the items change the segments")]
    pub fn item_look(mut self, item_look: Look) -> Self {
        self.item_look = item_look;
        self
    }
}

impl RenderOnce for Segments {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let on_value_change = self.on_value_change;
        let change_value = move |next_values: Vec<String>| {
            let picked = next_values.into_iter().next();
            if let (Some(picked), Some(on_value_change)) = (picked, &on_value_change) {
                on_value_change.call(picked);
            }
        };
        let item_look = cn([segment(), self.item_look]);
        let items = self.segments.into_iter().map(|segment| {
            ToggleGroupItem::new()
                .key(segment.value.clone())
                .value(segment.value)
                .disabled(segment.is_disabled)
                .look(item_look.clone())
                .child(segment.label)
        });
        ToggleGroup::new()
            .aria_label(self.label)
            .value(vec![self.value.to_string()])
            .on_value_change(change_value)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb())
            .look(cn([segments(), self.look]))
            .children(items)
    }
}
