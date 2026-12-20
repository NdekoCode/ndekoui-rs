use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::collapsible::Collapsible;

use super::brand_mark::LoomboardMark;
use super::desktop_nav::DesktopNav;
use super::mobile_menu::{MobileMenuPanel, MobileMenuTrigger};

/// The site navbar: a menu panel that resizes and slides between Product,
/// Solutions and Resources, with an expanding menu on phones.
#[component]
pub fn SiteHeader() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let open = Signal::derive(move || is_open.get());
    let is_open_2 = Signal::derive(move || is_open.get());
    let close_menu = move |_| is_open.set(false);
    view! {
        <header class="px-4 sm:px-6 lg:px-8">
            <Collapsible
                open=open
                on_open_change=move |value: bool| is_open.set(value)
                class="mx-auto max-w-6xl"
            >
                <div class="flex h-16 items-center gap-6">
                    <a
                        href="#"
                        class="focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]"
                    >
                        <LoomboardMark />
                        "Loomboard"
                    </a>
                    <DesktopNav />
                    <div class="ms-auto hidden items-center gap-1 md:flex">
                        <Button variant=ButtonVariant::Ghost href="#">"Sign in"</Button>
                        <Button href="#">"Start free"</Button>
                    </div>
                    <div class="ms-auto md:hidden">
                        <MobileMenuTrigger is_open=is_open_2 />
                    </div>
                </div>
                <MobileMenuPanel on_navigate=close_menu />
            </Collapsible>
        </header>
    }
}
