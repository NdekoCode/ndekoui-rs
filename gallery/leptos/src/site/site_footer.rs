use leptos::prelude::*;
use ndekoui_leptos::date::use_today;
use ndekoui_leptos::icons::{
    ArrowUpRightIcon, GithubIcon, HeartIcon, Icon, IconProps, LinkedinBrandIcon, TwitterXIcon,
};

use super::logo::NdekoUiLogo;
use super::navigation::{FooterColumn, FooterLink, REPOSITORY_URL, SPONSOR_URL, footer_columns};
use super::tray::{Tray, TrayCell};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const AUTHOR_NAME: &str = "Arick Bulakali";

const AUTHOR_URL: &str = "https://ndekocode.dev";

struct ProfileLink {
    href: &'static str,
    label: &'static str,
    icon: Icon,
}

const AUTHOR_PROFILES: [ProfileLink; 3] = [
    ProfileLink {
        href: "https://github.com/NdekoCode",
        label: "Arick Bulakali on GitHub",
        icon: GithubIcon,
    },
    ProfileLink {
        href: "https://www.linkedin.com/in/ndekocode",
        label: "Arick Bulakali on LinkedIn",
        icon: LinkedinBrandIcon,
    },
    ProfileLink {
        href: "https://x.com/ndekocode",
        label: "Arick Bulakali on X",
        icon: TwitterXIcon,
    },
];

const FOOTER_LINK: &str = "rounded-sm text-[13px] text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";

const PROFILE_LINK: &str = "-m-1 flex rounded-sm p-1 text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50";

const WORDMARK_TILES: [&str; 3] = [
    "absolute drop-shadow-[0_8px_14px_rgb(0_0_0/0.25)] left-[1%] top-[-6%] size-[clamp(2.5rem,6.5vw,5rem)] -rotate-12",
    "absolute drop-shadow-[0_8px_14px_rgb(0_0_0/0.25)] right-[2%] top-[-14%] size-[clamp(2.25rem,5.5vw,4.25rem)] rotate-12",
    "absolute drop-shadow-[0_8px_14px_rgb(0_0_0/0.25)] left-[52%] top-[-10%] size-[clamp(1.75rem,3.5vw,2.75rem)] rotate-6",
];

#[component]
fn Wordmark() -> impl IntoView {
    let tile_of = |class: &'static str| view! { <NdekoUiLogo class /> };
    view! {
        <div
            aria-hidden="true"
            class="relative mx-auto mt-16 flex w-full max-w-7xl justify-center px-4 select-none md:px-8"
        >
            <span class="text-foreground/[0.12] mask-b-from-35% mask-b-to-95% text-[clamp(4.5rem,23.5vw,18.5rem)] leading-[0.82] font-semibold">
                "ndekoui"
            </span>
            {WORDMARK_TILES.into_iter().map(tile_of).collect_view()}
        </div>
    }
}

#[component]
fn AuthorProfiles() -> impl IntoView {
    let profile_of = |profile: ProfileLink| {
        let draw_icon = profile.icon;
        let props = IconProps::builder().class("size-4").build();
        view! {
            <li class="flex">
                <a href=profile.href aria-label=profile.label class=PROFILE_LINK>
                    {draw_icon(props)}
                </a>
            </li>
        }
    };
    view! {
        <ul class="flex items-center gap-3">
            {AUTHOR_PROFILES.into_iter().map(profile_of).collect_view()}
        </ul>
    }
}

fn footer_link_view(link: FooterLink) -> impl IntoView {
    view! {
        <li>
            <a href=link.href class=FOOTER_LINK>
                {link.label}
            </a>
        </li>
    }
}

fn footer_column_view(column: FooterColumn) -> impl IntoView {
    let links = column.links.into_iter().map(footer_link_view);
    view! {
        <TrayCell class="flex flex-col gap-3 p-5">
            <p class="text-foreground text-[13px] font-medium">{column.title}</p>
            <ul class="flex flex-col gap-2.5">{links.collect_view()}</ul>
        </TrayCell>
    }
}

#[component]
pub fn SiteFooter() -> impl IntoView {
    let columns = footer_columns().into_iter().map(footer_column_view);
    let today = use_today();
    let year = move || today.get().map(|day| day.year());
    view! {
        <footer class="relative isolate overflow-hidden pt-4">
            <div class="mx-auto w-full max-w-7xl px-4 md:px-8">
                <Tray>
                    <TrayCell class="flex flex-wrap items-center justify-between gap-6 p-5">
                        <div class="flex max-w-md flex-col gap-2.5">
                            <a
                                href="/"
                                class="focus-visible:ring-ring/50 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                            >
                                <NdekoUiLogo class="size-7" />
                                "ndekoui"
                            </a>
                            <p class="text-muted-foreground text-[13px] text-pretty">
                                "Open-source components for Leptos, Dioxus and GPUI that animate every change of state, installed with one command."
                            </p>
                        </div>
                        <div class="flex items-center gap-2">
                            <Button variant=ButtonVariant::Outline href=SPONSOR_URL>
                                <HeartIcon />
                                "Sponsor"
                            </Button>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Icon
                                href=REPOSITORY_URL
                                attr:aria-label="ndekoui-rs on GitHub"
                            >
                                <GithubIcon />
                            </Button>
                        </div>
                    </TrayCell>
                    <div class="grid grid-cols-2 gap-1.5 lg:grid-cols-4">
                        {columns.collect_view()}
                    </div>
                    <div class="text-muted-foreground flex flex-wrap items-center justify-between gap-x-6 gap-y-2 px-5 py-3 text-[13px]">
                        <p>"© " {year} " ndekoui, free and open source"</p>
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-2">
                            <p>
                                "Built by "
                                <a
                                    href=AUTHOR_URL
                                    class="text-foreground focus-visible:ring-ring/50 inline-flex items-center gap-0.5 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                                >
                                    {AUTHOR_NAME}
                                    <ArrowUpRightIcon class="size-3.5" />
                                </a>
                            </p>
                            <AuthorProfiles />
                        </div>
                    </div>
                </Tray>
            </div>
            <Wordmark />
        </footer>
    }
}
