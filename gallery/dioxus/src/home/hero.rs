use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;

use super::pause_offscreen::PauseOffscreen;
use super::section_heading::{DISPLAY_TITLE, SECTION_LEAD};
use super::state_chip::StateChip;
use super::tile_field::TileField;
use crate::components::core::globe::Globe;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::mcp::content::MCP_PAGE_PATH;
use crate::site::framework_switch::FrameworkMark;
use crate::site::frameworks::Framework;

const FERRIS: &str = include_str!("../../../shared/ferris.svg");

const GLOBE_TILT: f64 = -34.0;

const GLOBE_TURN_SECONDS: f64 = 160.0;

const GLOBE_SCALE: f64 = 2.051;

const GLOBE_OFFSET: (f64, f64) = (0.0, 0.4003);

const GLOBE_DOTS: f64 = 32000.0;

const SETTLE_STEP_MS: usize = 70;

const EDITORS: [BrandSlug; 3] = [BrandSlug::ClaudeCode, BrandSlug::Codex, BrandSlug::Cursor];

const EDITOR_DISC: &str = "bg-card hairline-ring ring-border flex size-6 items-center justify-center rounded-full [&_svg]:size-3.5";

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
fn EditorDiscs() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "-ms-1.5 flex -space-x-1.5",
            for editor in EDITORS {
                span { class: EDITOR_DISC, BrandLogo { brand: editor } }
            }
        }
    }
}

#[component]
fn InlineMark(framework: Framework) -> Element {
    rsx! {
        span { class: "mx-0.5 inline-flex align-[-0.12em] [&_img]:size-[0.95em]",
            FrameworkMark { framework }
        }
    }
}

#[component]
fn InstallSentence() -> Element {
    let classes = cn(&[SECTION_LEAD, "max-w-2xl"]);
    rsx! {
        p { class: classes,
            span { class: "text-foreground font-medium",
                "Built for "
                InlineMark { framework: Framework::Leptos }
                " Leptos, "
                InlineMark { framework: Framework::Dioxus }
                " Dioxus and "
                InlineMark { framework: Framework::Gpui }
                " GPUI, added with one command. "
            }
            span { class: "sm:block", "Free, open source and yours to change." }
        }
    }
}

#[component]
pub fn HomeHero(children: Element) -> Element {
    let title_class = cn(&[DISPLAY_TITLE, "max-w-5xl"]);
    rsx! {
        section {
            aria_labelledby: "home-title",
            class: "flex flex-col items-center px-2 pt-4 text-center sm:px-4",
            HeroScene {}
            div { class: "flex flex-col items-center gap-6 px-2",
                Settle { step: 0, entrance: Entrance::ShownAtOnce,
                    h1 { id: "home-title", class: title_class,
                        "Rust components that animate every change of "
                        StateChip { word: "state" }
                    }
                }
                Settle { step: 1, InstallSentence {} }
            }
            Settle { step: 2, class: "mt-8 flex flex-wrap items-center justify-center gap-3",
                Button { size: ButtonSize::Lg, class: "rounded-full px-5", href: "/components",
                    "Browse components"
                    ArrowRightIcon {}
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    class: "rounded-full px-5",
                    href: MCP_PAGE_PATH,
                    EditorDiscs {}
                    "Connect your editor"
                }
            }
            Settle { step: 3, entrance: Entrance::Large, class: "mt-12 w-full max-w-[112rem] sm:mt-14",
                {children}
            }
        }
    }
}
