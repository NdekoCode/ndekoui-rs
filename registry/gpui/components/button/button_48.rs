use ndekoui_gpui::icons::{FacebookBrandIcon, GithubIcon, GoogleBrandIcon, Icon, TwitterXIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

struct Provider {
    name: &'static str,
    icon: Icon,
}

const PROVIDERS: [Provider; 4] = [
    Provider {
        name: "Google",
        icon: GoogleBrandIcon,
    },
    Provider {
        name: "X",
        icon: TwitterXIcon,
    },
    Provider {
        name: "Facebook",
        icon: FacebookBrandIcon,
    },
    Provider {
        name: "GitHub",
        icon: GithubIcon,
    },
];

pub struct Button48 {
    key: Key,
}

component!(Button48);
ndekoui_gpui::default_new!(Button48);

#[allow(dead_code)]
impl Button48 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button48 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .children(PROVIDERS.iter().map(|provider| {
                Button::new()
                    .key(provider.name)
                    .look(Look::new().after(|look| look.flex_1()))
                    .variant(ButtonVariant::Secondary)
                    .child(
                        div()
                            .look(Look::new().pointer_events_none().mr_2().flex().flex_1())
                            .child(
                                (provider.icon)
                                    .draw()
                                    .look(Look::new().opacity(0.6))
                                    .into_any_element(),
                            ),
                    )
                    .child(format!("Sign in with {}", provider.name))
            }))
    }
}
