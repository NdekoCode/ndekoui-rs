use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

fn provider_of(provider: &Provider) -> impl IntoView + use<> {
    let name = provider.name;
    let icon = provider.icon;
    let aria_label = format!("Sign in with {name}");
    let glyph = icon(IconProps::builder().build());
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Icon
            attr:aria-label=aria_label
            class="flex-1"
        >
            {glyph}
        </Button>
    }
}

/// The four sign in icon buttons sharing the full width.
#[component]
pub fn Button46() -> impl IntoView {
    let providers = PROVIDERS.iter().map(provider_of);
    let providers = providers.collect_view();
    view! { <div class="flex flex-wrap gap-2">{providers}</div> }
}
