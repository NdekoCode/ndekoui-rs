//! The first screen of the home page, as `app/_home/home-hero.tsx` draws
//! it, without its link to a repository.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, TerminalIcon};

use super::pause_offscreen::PauseOffscreen;
use super::section_heading::DISPLAY_TITLE;
use super::tile_field::TileField;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::button::{Button, ButtonSize};
use crate::site::framework_switch::FrameworkMark;
use crate::site::frameworks::Framework;

/// One grain wash of the primary colour poured from the top centre of the
/// hero.
const HERO_WASH: &str = "grain-wash absolute inset-x-0 top-0 h-[40rem] [--wash-a:50%_0%] [--wash-b:50%_0%] [--wash-strength:0.5]";

const SETTLE_STEP_MS: usize = 70;

/// Editors and assistants that start a local MCP server, among those the
/// registry has a mark for.
const CLIENTS: [BrandSlug; 6] = [
    BrandSlug::ClaudeCode,
    BrandSlug::Codex,
    BrandSlug::Cursor,
    BrandSlug::Windsurf,
    BrandSlug::Gemini,
    BrandSlug::Zed,
];

/// How a line of the hero enters.
#[derive(Clone, Copy, Default, PartialEq)]
enum Entrance {
    #[default]
    Settle,
    /// A large surface fades and rises without the blur.
    Large,
    /// The title, the largest text of the page, sharpens and rises without
    /// fading in: a browser counts a line still at opacity 0 as not shown.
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

/// One line of the hero: it sharpens and rises into place on load, a beat
/// after the line above it.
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

/// Behind the header and the hero: the brand glow and the tiles.
#[component]
pub fn HeroBackdrop() -> Element {
    rsx! {
        PauseOffscreen { class: "pointer-events-none absolute inset-x-0 top-0 -z-10 h-[64rem] mask-b-from-60%",
            div { aria_hidden: "true", class: HERO_WASH }
            TileField { class: "top-24" }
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
                "cargo"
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

/// The first screen. Its children are the product view, which settles last.
#[component]
pub fn HomeHero(component_phrase: String, children: Element) -> Element {
    let title_class = cn(&[DISPLAY_TITLE, "max-w-4xl"]);
    rsx! {
        section {
            aria_labelledby: "home-title",
            class: "flex flex-col items-center px-4 pt-10 text-center sm:pt-14",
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
                Button { size: ButtonSize::Lg, class: "rounded-full px-5", href: "/components",
                    "Browse components"
                    ArrowRightIcon {}
                }
            }
            Settle { step: 5, entrance: Entrance::Large, class: "mt-12 w-full max-w-7xl sm:mt-14 md:px-4",
                {children}
            }
            Settle { step: 7, class: "mt-20 sm:mt-24", WorksWith {} }
        }
    }
}
