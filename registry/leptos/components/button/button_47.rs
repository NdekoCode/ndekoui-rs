use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

fn provider_of(provider: &Provider) -> impl IntoView + use<> {
    let name = provider.name;
    let icon = provider.icon;
    let glyph = icon(IconProps::builder().class("me-1").build());
    view! { <Button variant=ButtonVariant::Outline>{glyph} "Sign in with " {name}</Button> }
}

/// Stacked outline buttons that name each sign in provider.
#[component]
pub fn Button47() -> impl IntoView {
    let providers = PROVIDERS.iter().map(provider_of);
    let providers = providers.collect_view();
    view! { <div class="flex flex-col gap-2">{providers}</div> }
}
