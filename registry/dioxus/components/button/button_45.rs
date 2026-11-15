use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    FacebookBrandIcon, GithubIcon, GoogleBrandIcon, Icon, IconProps, TwitterXIcon,
};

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

/// Four icon buttons to sign in with Google, Facebook, X or GitHub.
#[component]
pub fn Button45() -> Element {
    rsx! {
        div { class: "inline-flex flex-wrap gap-2",
            for provider in PROVIDERS.iter() {
                Button {
                    key: "{provider.name}",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    aria_label: "Sign in with {provider.name}",
                    {(provider.icon)(IconProps::default())}
                }
            }
        }
    }
}
