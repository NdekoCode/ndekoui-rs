use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{GithubIcon, StarIcon};

use super::framework_switch::FrameworkSwitch;
use super::logo::NdekoUiLogo;
use super::navigation::REPOSITORY_URL;
use super::section_menu::SectionMenu;
use super::section_navigation::SectionNavigation;
use super::site_search::SiteSearch;
use super::theme_toggle::ThemeToggle;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SCROLLED_AFTER_PX: f64 = 8.0;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

const ROW: &str =
    "mx-auto flex h-16 w-full items-center gap-4 px-4 md:grid md:grid-cols-[1fr_auto_1fr]";

fn has_left_top() -> bool {
    let scroll_y = window().scroll_y().unwrap_or_default();
    scroll_y > SCROLLED_AFTER_PX
}

fn bar_class_of(is_scrolled: bool) -> String {
    if is_scrolled {
        return cn(&[BAR, SCROLLED_BAR]);
    }
    BAR.to_string()
}

fn container_width_of(is_wide: bool) -> &'static str {
    if is_wide {
        return "max-w-7xl md:px-8";
    }
    "max-w-6xl md:px-6"
}

#[component]
fn GithubStarLink() -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            class="hidden rounded-full lg:inline-flex"
            href=REPOSITORY_URL
            attr:aria-label="Star ndekoui-rs on GitHub"
        >
            <GithubIcon />
            "Star"
            <StarIcon class="text-muted-foreground" />
        </Button>
    }
}

#[component]
pub fn SiteHeader(#[prop(optional)] is_wide: bool) -> impl IntoView {
    let is_scrolled = RwSignal::new(false);

    Effect::new(move |_| {
        is_scrolled.set(has_left_top());
        let read_scroll = move |_| is_scrolled.set(has_left_top());
        let listener = window_event_listener(ev::scroll, read_scroll);
        on_cleanup(move || listener.remove());
    });

    let location = window().location();
    let path = location.pathname().unwrap_or_default();
    let path = StoredValue::new(path);
    let bar_class = move || bar_class_of(is_scrolled.get());
    let scrolled_state = move || is_scrolled.get().to_string();
    let row_class = cn(&[ROW, container_width_of(is_wide)]);
    view! {
        <header data-scrolled=scrolled_state class=bar_class>
            <div class=row_class>
                <SectionNavigation path />
                <div class="flex items-center gap-3 md:gap-2 lg:gap-3">
                    <a
                        href="/"
                        class="focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                    >
                        <NdekoUiLogo class="size-7" />
                        <span class="max-[22.5rem]:sr-only md:max-lg:sr-only">"ndekoui"</span>
                    </a>
                    <FrameworkSwitch />
                </div>
                <div class="ml-auto flex items-center gap-1 md:justify-self-end">
                    <SiteSearch />
                    <SectionMenu path />
                    <ThemeToggle />
                    <GithubStarLink />
                </div>
            </div>
        </header>
    }
}
