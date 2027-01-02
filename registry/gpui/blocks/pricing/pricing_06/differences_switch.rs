use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Swap;
use crate::components::ui::switch::Switch;

use super::comparison::filter_summary_of;

pub struct DifferencesSwitch {
    key: Key,
    is_on: bool,
    on_change: EventHandler<bool>,
    look: Option<Look>,
}

component!(DifferencesSwitch);
ndekoui_gpui::default_new!(DifferencesSwitch);

#[allow(dead_code)]
impl DifferencesSwitch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_on: false,
            on_change: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for DifferencesSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_on,
            on_change,
            look,
            ..
        } = self;

        let summary = filter_summary_of(is_on);
        let caller = look.unwrap_or_default();
        let looks = cn([Look::new().flex().flex_col().gap_1p5(), caller]);
        div()
            .look(looks)
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .w_fit()
                            .cursor_pointer()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        Switch::new()
                            .checked(is_on)
                            .on_checked_change(move |event| on_change.call(event)),
                    )
                    .child("Only differences"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        Swap::new()
                            .swap_key(summary.clone())
                            .content(move || summary.clone()),
                    ),
            )
    }
}
