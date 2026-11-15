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

/// The four sign in icon buttons sharing the full width.
#[component]
pub fn Button46() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for provider in PROVIDERS.iter() {
                Button {
                    key: "{provider.name}",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    aria_label: "Sign in with {provider.name}",
                    class: "flex-1",
                    {(provider.icon)(IconProps::default())}
                }
            }
        }
    }
}
