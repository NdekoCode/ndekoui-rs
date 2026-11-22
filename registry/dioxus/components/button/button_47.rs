use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    FacebookBrandIcon, GithubIcon, GoogleBrandIcon, Icon, IconProps, TwitterXIcon,
};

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

/// Stacked outline buttons that name each sign in provider.
#[component]
pub fn Button47() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            for provider in PROVIDERS.iter() {
                Button { key: "{provider.name}", variant: ButtonVariant::Outline,
                    {
                        (provider
                            .icon)(IconProps {
                            class: Some("me-1".to_string()),
                            ..Default::default()
                        })
                    }
                    "Sign in with "
                    "{provider.name}"
                }
            }
        }
    }
}
