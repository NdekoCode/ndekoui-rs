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

/// Stacked buttons with the icon at the start and the label centred.
#[component]
pub fn Button48() -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            for provider in PROVIDERS.iter() {
                Button {
                    key: "{provider.name}",
                    variant: ButtonVariant::Secondary,
                    class: "after:flex-1",
                    span { class: "pointer-events-none me-2 flex flex-1",
                        {
                            (provider
                                .icon)(IconProps {
                                class: Some("opacity-60".to_string()),
                                ..Default::default()
                            })
                        }
                    }
                    "Sign in with "
                    "{provider.name}"
                }
            }
        }
    }
}
