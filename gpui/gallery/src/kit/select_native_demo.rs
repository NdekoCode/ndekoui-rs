use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

const TIME_ZONES: [(&str, &str); 6] = [
    ("Berlin", "europe-berlin"),
    ("Kinshasa", "africa-kinshasa"),
    ("Lagos", "africa-lagos"),
    ("New York", "america-new-york"),
    ("São Paulo", "america-sao-paulo"),
    ("Tokyo", "asia-tokyo"),
];

const DEFAULT_ZONE: &str = "europe-berlin";

pub struct SelectNativeDemo {
    key: Key,
}

component!(SelectNativeDemo);
ndekoui_gpui::default_new!(SelectNativeDemo);

#[allow(dead_code)]
impl SelectNativeDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SelectNativeDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
            .child(
                Label::new()
                    .r#for("kit-native-time-zone")
                    .child("Time zone"),
            )
            .child(SelectNative::new().id("kit-native-time-zone").children(
                TIME_ZONES.into_iter().map(|(label, value)| {
                    SelectOption::new()
                        .value(value)
                        .selected(value == DEFAULT_ZONE)
                        .child(label)
                }),
            ))
    }
}
