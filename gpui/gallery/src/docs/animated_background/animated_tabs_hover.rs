use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_background::{
    AnimatedBackground, AnimatedBackgroundItem, AnimatedBackgroundItemAs,
};

const TRAVEL: Transition = Transition::spring(0.3, 0.2);

const TABS: [&str; 4] = ["Home", "About", "Services", "Contact"];

pub struct AnimatedTabsHover {
    key: Key,
}

component!(AnimatedTabsHover);
ndekoui_gpui::default_new!(AnimatedTabsHover);

#[allow(dead_code)]
impl AnimatedTabsHover {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedTabsHover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().flex().flex_row()).child(
            AnimatedBackground::new()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.06))
                        .rounded(theme().radius_md),
                )
                .default_value(TABS[0])
                .transition(TRAVEL)
                .enable_hover(true)
                .children(TABS.into_iter().map(|tab| {
                    AnimatedBackgroundItem::new()
                        .key(tab)
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2p5()
                                .py_1()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .transition(Moves::COLORS, 300, Curve::Default)
                                .hover(|look| look.text_color(theme().foreground)),
                        )
                        .id(tab)
                        .r#as(AnimatedBackgroundItemAs::Button)
                        .child(tab)
                })),
        )
    }
}
