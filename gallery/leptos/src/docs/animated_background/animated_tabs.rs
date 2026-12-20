//! The icon tabs of ndekoui's Animated Background page, as
//! `app/docs/animated-background/animated-tabs.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::icons::{HomeIcon, Icon, IconProps, PhoneIcon, SettingsIcon, UserIcon};
use ndekoui_leptos::motion::Transition;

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

#[component]
pub fn AnimatedTabs() -> impl IntoView {
    let tabs = || {
        TABS
            .iter()
            .map(|tab| {
                let icon_props = IconProps::builder().class("size-5").build();
                let icon = (tab.icon)(icon_props);
                view! {
                    <AnimatedBackgroundItem
                        id=tab.label
                        r#as=AnimatedBackgroundItemAs::Button
                        attr:r#type="button"
                        attr:aria-label=tab.label
                        class="text-muted-foreground data-[checked=true]:text-foreground inline-flex size-9 items-center justify-center transition-colors duration-100 focus-visible:outline-2"
                    >
                        {icon}
                    </AnimatedBackgroundItem>
                }
            })
            .collect_view()
    };
    view! {
        <div class="absolute bottom-8">
            <div class="bg-card hairline-ring ring-border flex w-full space-x-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <AnimatedBackground
                    default_value=TABS[0].label
                    class="bg-foreground/[0.06] rounded-lg"
                    transition=TRAVEL
                >
                    {tabs()}
                </AnimatedBackground>
            </div>
        </div>
    }
}
