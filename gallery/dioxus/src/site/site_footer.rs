use dioxus::prelude::*;
use ndekoui_dioxus::date::use_today;
use ndekoui_dioxus::icons::{
    ArrowUpRightIcon, GithubIcon, HeartIcon, Icon, IconProps, LinkedinBrandIcon, TwitterXIcon,
};

use super::logo::NdekoUiLogo;
use super::navigation::{REPOSITORY_URL, SPONSOR_URL, footer_columns};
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
fn Wordmark() -> Element {
    rsx! {
        div {
            "aria-hidden": "true",
            class: "relative mx-auto mt-16 flex w-full max-w-7xl justify-center px-4 select-none md:px-8",
            span { class: "text-foreground/[0.12] mask-b-from-35% mask-b-to-95% text-[clamp(4.5rem,23.5vw,18.5rem)] leading-[0.82] font-semibold",
                "ndekoui"
            }
            for class in WORDMARK_TILES {
                NdekoUiLogo { key: "{class}", class }
            }
        }
    }
}

fn profile_icon(icon: Icon) -> Element {
    icon(IconProps {
        class: Some("size-4".to_string()),
        ..IconProps::default()
    })
}

#[component]
fn AuthorProfiles() -> Element {
    rsx! {
        ul { class: "flex items-center gap-3",
            for profile in AUTHOR_PROFILES {
                li { key: "{profile.href}", class: "flex",
                    a {
                        href: profile.href,
                        "aria-label": profile.label,
                        class: PROFILE_LINK,
                        {profile_icon(profile.icon)}
                    }
                }
            }
        }
    }
}

#[component]
pub fn SiteFooter() -> Element {
    let columns = use_hook(footer_columns);
    let today = use_today();
    let year = today().map(|day| day.year().to_string());
    let year = year.unwrap_or_default();
    rsx! {
        footer { class: "relative isolate overflow-hidden pt-4",
            div { class: "mx-auto w-full max-w-7xl px-4 md:px-8",
                Tray {
                    TrayCell { class: "flex flex-wrap items-center justify-between gap-6 p-5",
                        div { class: "flex max-w-md flex-col gap-2.5",
                            a {
                                href: "/",
                                class: "focus-visible:ring-ring/50 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]",
                                NdekoUiLogo { class: "size-7" }
                                "ndekoui"
                            }
                            p { class: "text-muted-foreground text-[13px] text-pretty",
                                "Open-source components for Leptos, Dioxus and GPUI that animate every change of state, installed with one command."
                            }
                        }
                        div { class: "flex items-center gap-2",
                            Button { variant: ButtonVariant::Outline, href: SPONSOR_URL,
                                HeartIcon {}
                                "Sponsor"
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                href: REPOSITORY_URL,
                                "aria-label": "ndekoui-rs on GitHub",
                                GithubIcon {}
                            }
                        }
                    }
                    div { class: "grid grid-cols-2 gap-1.5 lg:grid-cols-4",
                        for column in columns {
                            TrayCell { key: "{column.title}", class: "flex flex-col gap-3 p-5",
                                p { class: "text-foreground text-[13px] font-medium", {column.title} }
                                ul { class: "flex flex-col gap-2.5",
                                    for link in column.links {
                                        li { key: "{link.href}",
                                            a { href: link.href, class: FOOTER_LINK, {link.label} }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "text-muted-foreground flex flex-wrap items-center justify-between gap-x-6 gap-y-2 px-5 py-3 text-[13px]",
                        p { "© {year} ndekoui, free and open source" }
                        div { class: "flex flex-wrap items-center gap-x-4 gap-y-2",
                            p {
                                "Built by "
                                a {
                                    href: AUTHOR_URL,
                                    class: "text-foreground focus-visible:ring-ring/50 inline-flex items-center gap-0.5 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                                    {AUTHOR_NAME}
                                    ArrowUpRightIcon { class: "size-3.5" }
                                }
                            }
                            AuthorProfiles {}
                        }
                    }
                }
            }
            Wordmark {}
        }
    }
}
