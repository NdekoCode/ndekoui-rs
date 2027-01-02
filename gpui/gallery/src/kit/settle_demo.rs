use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

pub struct SettleDemo {
    key: Key,
}

component!(SettleDemo);
ndekoui_gpui::default_new!(SettleDemo);

#[allow(dead_code)]
impl SettleDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SettleDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let round = use_signal(window, cx, || 0_u32);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .children(std::iter::once(round()).map(|current| {
                Settle::new()
                    .key(current.to_string())
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .is_shown(true)
                    .child(
                        SettleItem::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Quarterly vendor review"),
                    )
                    .child(
                        SettleItem::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Six lines above the list price"),
                    )
                    .child(
                        SettleItem::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("A credit request waits for you"),
                    )
            }))
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| *round.write() += 1)
                    .child("Play again"),
            )
    }
}
