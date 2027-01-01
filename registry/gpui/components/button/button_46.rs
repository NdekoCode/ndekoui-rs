use ndekoui_gpui::icons::{FacebookBrandIcon, GithubIcon, GoogleBrandIcon, Icon, TwitterXIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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
        name: "Facebook",
        icon: FacebookBrandIcon,
    },
    Provider {
        name: "X",
        icon: TwitterXIcon,
    },
    Provider {
        name: "GitHub",
        icon: GithubIcon,
    },
];

pub struct Button46 {
    key: Key,
}

component!(Button46);
ndekoui_gpui::default_new!(Button46);

#[allow(dead_code)]
impl Button46 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button46 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_wrap().gap_2())
            .children(PROVIDERS.iter().map(|provider| {
                Button::new()
                    .key(provider.name)
                    .look(Look::new().flex_1())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label(format!("Sign in with {}", provider.name))
                    .child((provider.icon).draw().into_any_element())
            }))
    }
}
