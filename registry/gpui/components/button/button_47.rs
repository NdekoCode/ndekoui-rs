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

pub struct Button47 {
    key: Key,
}

component!(Button47);
ndekoui_gpui::default_new!(Button47);

#[allow(dead_code)]
impl Button47 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button47 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .children(PROVIDERS.iter().map(|provider| {
                Button::new()
                    .key(provider.name)
                    .variant(ButtonVariant::Outline)
                    .child(
                        (provider.icon)
                            .draw()
                            .look(Look::new().mr_1())
                            .into_any_element(),
                    )
                    .child(format!("Sign in with {}", provider.name))
            }))
    }
}
