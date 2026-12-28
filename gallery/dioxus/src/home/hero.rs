use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, GithubIcon, TerminalIcon};

use super::pause_offscreen::PauseOffscreen;
use super::section_heading::DISPLAY_TITLE;
use super::tile_field::TileField;
use crate::components::core::globe::Globe;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::site::framework_switch::FrameworkMark;
use crate::site::frameworks::Framework;
use crate::site::navigation::REPOSITORY_URL;

const FERRIS: &str = include_str!("../../../shared/ferris.svg");

const GLOBE_TILT: f64 = -34.0;

const GLOBE_TURN_SECONDS: f64 = 160.0;

const GLOBE_SCALE: f64 = 2.051;

const GLOBE_OFFSET: (f64, f64) = (0.0, 0.4003);

const GLOBE_DOTS: f64 = 32000.0;

const SETTLE_STEP_MS: usize = 70;

const CLIENTS: [BrandSlug; 6] = [
    BrandSlug::ClaudeCode,
    BrandSlug::Codex,
    BrandSlug::Cursor,
    BrandSlug::Windsurf,
    BrandSlug::Gemini,
    BrandSlug::Zed,
];

#[derive(Clone, Copy, Default, PartialEq)]
enum Entrance {
    #[default]
    Settle,
    Large,
    ShownAtOnce,
}

impl Entrance {
    fn class(self) -> &'static str {
        match self {
            Self::Settle => "motion-safe:animate-settle",
            Self::Large => "motion-safe:animate-settle-plain",
            Self::ShownAtOnce => "motion-safe:animate-sharpen",
        }
    }
}

#[component]
fn Settle(
    step: usize,
    #[props(default)] entrance: Entrance,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let delay = step * SETTLE_STEP_MS;
    let classes = cn(&[entrance.class(), class]);
    rsx! {
        div { style: "animation-delay:{delay}ms", class: classes, {children} }
    }
}

#[component]
pub fn HeroBackdrop() -> Element {
    rsx! {
        PauseOffscreen { class: "pointer-events-none absolute inset-x-0 top-0 -z-10 h-[64rem] mask-b-from-60%",
            TileField { class: "top-24" }
        }
    }
}

#[component]
fn HeroScene() -> Element {
    rsx! {
        PauseOffscreen { class: "hero-scene",
            div { aria_hidden: "true",
                div { class: "hero-scene-glow" }
                div { class: "hero-scene-ground",
                    div { class: "hero-scene-planet",
                        div { class: "hero-scene-globe", inert: true,
                            Globe {
                                tilt: GLOBE_TILT,
                                turn_duration: GLOBE_TURN_SECONDS,
                                scale: GLOBE_SCALE,
                                offset: GLOBE_OFFSET,
                                dots: GLOBE_DOTS,
                                class: "max-w-none",
                            }
                        }
                    }
                }
                div { class: "hero-scene-crab", dangerous_inner_html: FERRIS }
            }
        }
    }
}

#[component]
fn BuiltWith() -> Element {
    rsx! {
        p { class: "flex flex-wrap items-center justify-center gap-x-6 gap-y-2 text-base font-medium",
            span { class: "flex items-center gap-2",
                "Built for"
                FrameworkMark { framework: Framework::Leptos }
                "Leptos and"
                FrameworkMark { framework: Framework::Dioxus }
                "Dioxus"
            }
            span { class: "flex items-center gap-2",
                "Installed with"
                TerminalIcon { class: "size-4" }
                "cargo or npx"
            }
        }
    }
}

fn client_view_of(client: BrandSlug) -> Element {
    let name = client.brand().title;
    rsx! {
        li {
            title: name,
            class: "text-foreground/70 flex items-center opacity-80",
            BrandLogo { brand: client, class: "size-7 text-current dark:text-current" }
            span { class: "sr-only", "{name}" }
        }
    }
}

#[component]
fn WorksWith() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-5",
            p { class: "text-muted-foreground text-sm", "Connect it to the tools you already use" }
            ul { class: "flex max-w-2xl flex-wrap justify-center gap-x-8 gap-y-5 grayscale",
                for client in CLIENTS {
                    {client_view_of(client)}
                }
            }
        }
    }
}

#[component]
pub fn HomeHero(component_phrase: String, children: Element) -> Element {
    let title_class = cn(&[DISPLAY_TITLE, "max-w-4xl"]);
    rsx! {
        section {
            aria_labelledby: "home-title",
            class: "flex flex-col items-center px-4 pt-4 text-center",
            HeroScene {}
            div { class: "flex flex-col items-center gap-5",
                Settle { step: 0,
                    p { class: "bg-card/80 text-primary-ink hairline-ring ring-border rounded-full px-3 py-1 text-xs font-medium shadow-[0_1px_2px_rgb(0_0_0/0.04)] backdrop-blur-sm",
                        "{component_phrase}"
                        span { class: "max-sm:hidden", ", free and open source" }
                    }
                }
                Settle { step: 1, entrance: Entrance::ShownAtOnce,
                    h1 { id: "home-title", class: title_class,
                        span { class: "text-tint", "Rust components" }
                        " that animate every change of state"
                    }
                }
                Settle { step: 2, BuiltWith {} }
                Settle { step: 3,
                    p { class: "text-muted-foreground max-w-2xl text-base text-pretty sm:text-lg",
                        "Primitives, components, blocks and templates on one design language. One command adds the version your project needs, or let your editor fetch them through MCP."
                    }
                }
            }
            Settle { step: 4, class: "mt-8 flex flex-wrap items-center justify-center gap-3",
                Button { size: ButtonSize::Lg, class: "px-5", href: "/components",
                    "Browse components"
                    ArrowRightIcon {}
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    class: "px-5",
                    href: REPOSITORY_URL,
                    GithubIcon {}
                    "Star on GitHub"
                }
            }
            Settle { step: 5, entrance: Entrance::Large, class: "mt-12 w-full max-w-7xl sm:mt-14 md:px-4",
                {children}
            }
            Settle { step: 7, class: "mt-20 sm:mt-24", WorksWith {} }
        }
    }
}
