use ndekoui_gpui::icons::{HomeIcon, Icon, PhoneIcon, SettingsIcon, UserIcon};
use ndekoui_gpui::motion::Transition;
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_background::{
    AnimatedBackground, AnimatedBackgroundItem, AnimatedBackgroundItemAs,
};

const TRAVEL: Transition = Transition::spring(0.3, 0.2);

struct Tab {
    label: &'static str,
    icon: Icon,
}

const TABS: [Tab; 4] = [
    Tab {
        label: "Home",
        icon: HomeIcon,
    },
    Tab {
        label: "About",
        icon: UserIcon,
    },
    Tab {
        label: "Services",
        icon: SettingsIcon,
    },
    Tab {
        label: "Contact",
        icon: PhoneIcon,
    },
];

fn tab_icon(icon: Icon) -> AnyElement {
    icon.draw().look(Look::new().size_5()).into_any_element()
}

pub struct AnimatedTabs {
    key: Key,
}

component!(AnimatedTabs);
ndekoui_gpui::default_new!(AnimatedTabs);

#[allow(dead_code)]
impl AnimatedTabs {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().absolute().bottom_8()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .flex()
                        .w_full()
                        .gap_x_2()
                        .rounded(theme().radius_xl)
                        .p_2()
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                            .blur_radius(px(2.0))]),
                )
                .child(
                    AnimatedBackground::new()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .rounded(theme().radius_lg),
                        )
                        .default_value(TABS[0].label)
                        .transition(TRAVEL)
                        .children(TABS.into_iter().map(|tab| {
                            AnimatedBackgroundItem::new()
                                .key(tab.label)
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_9()
                                        .items_center()
                                        .justify_center()
                                        .transition(Moves::COLORS, 100, Curve::Default)
                                        .focus_visible(|look| look.outline_width(px(2.0)))
                                        .when_data("checked=true", |look| {
                                            look.text_color(theme().foreground)
                                        }),
                                )
                                .id(tab.label)
                                .r#as(AnimatedBackgroundItemAs::Button)
                                .aria_label(tab.label)
                                .child(tab_icon(tab.icon))
                        })),
                ),
        )
    }
}
