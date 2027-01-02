mod ai_kit;
mod announcement_bar;
mod closing_band;
mod editor_grid;
mod editor_marquee;
mod faq;
mod hero;
mod hero_showcase;
mod library_tray;
mod pause_offscreen;
mod pieces;
mod primitives_showcase;
mod replay;
pub mod reveal;
pub mod section_heading;
mod state_chip;
mod statement;
mod states;
mod tile_field;
mod tools_strip;
mod turns;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use self::ai_kit::AiKitSection;
use self::announcement_bar::AnnouncementBar;
use self::closing_band::ClosingBand;
use self::editor_grid::EditorGrid;
use self::editor_marquee::EditorMarquee;
use self::faq::HomeFaq;
use self::hero::{HeroBackdrop, HomeHero};
use self::hero_showcase::HeroShowcase;
use self::library_tray::LibraryTray;
use self::pause_offscreen::PauseOffscreen;
use self::primitives_showcase::PrimitivesShowcase;
use self::replay::ProjectReplay;
use self::reveal::{Reveal, use_reveal_watch};
use self::section_heading::SectionHeading;
use self::statement::Statement;
use self::states::StatesSection;
use self::tools_strip::ToolsStrip;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::mcp::content::MCP_PAGE_PATH;
use crate::registry::PRIMITIVE_COUNT;
use crate::site::site_footer::SiteFooter;
use crate::site::site_header::SiteHeader;

const PAGE_TITLE: &str = "ndekoui - Animated UI component library for Leptos, Dioxus and GPUI";

const PAGE_RHYTHM: &str = "flex flex-col gap-24 lg:gap-32";

const SECTION: &str = "mx-auto w-full max-w-7xl px-4 md:px-8";

const OPENING: &str = "mx-auto w-full max-w-7xl px-4 md:px-8 flex flex-col gap-12 lg:gap-16";

const SECTION_STACK: &str = "mx-auto w-full max-w-7xl px-4 md:px-8 flex flex-col gap-8";

#[component]
fn LinkButton(href: &'static str, label: &'static str) -> Element {
    rsx! {
        Button { variant: ButtonVariant::Outline, class: "rounded-full", href,
            {label}
            ArrowRightIcon {}
        }
    }
}

#[component]
pub fn HomePage() -> Element {
    use_reveal_watch();
    let primitives = count_label_of(PRIMITIVE_COUNT, "primitive", "primitives");
    let primitives_lead = format!("{primitives} on our own headless parts.");
    let every_primitive = rsx! {
        LinkButton { href: "/kit", label: "See every primitive" }
    };
    let setup = rsx! {
        LinkButton { href: MCP_PAGE_PATH, label: "See the setup" }
    };
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "relative isolate overflow-x-clip",
            HeroBackdrop {}
            AnnouncementBar {}
            SiteHeader { is_wide: true }
            main { class: PAGE_RHYTHM,
                HomeHero {
                    PauseOffscreen { HeroShowcase {} }
                }
                PauseOffscreen { class: SECTION, ToolsStrip {} }
                div { class: OPENING,
                    Statement {}
                    Reveal { is_large: true, LibraryTray {} }
                }
                PauseOffscreen { AiKitSection { class: SECTION_STACK } }
                PauseOffscreen { StatesSection { class: SECTION_STACK } }
                section { aria_labelledby: "primitives-title", class: SECTION_STACK,
                    SectionHeading {
                        id: "primitives-title",
                        title: "Try the pieces before you install them",
                        lead: primitives_lead,
                        description: "The motion you feel here is the motion you install.",
                        action: every_primitive,
                    }
                    Reveal { is_large: true,
                        PauseOffscreen { PrimitivesShowcase {} }
                    }
                }
                section { aria_labelledby: "replay-title", class: SECTION_STACK,
                    SectionHeading {
                        id: "replay-title",
                        title: "Ask in your editor, and it lands in your project",
                        lead: "The whole path in Claude Code, replayed.",
                        description: "The tools, the command and the files are the real ones.",
                    }
                    Reveal { is_large: true,
                        PauseOffscreen { ProjectReplay {} }
                    }
                }
                section {
                    aria_labelledby: "editor-title",
                    class: "flex flex-col gap-10 overflow-hidden lg:gap-14",
                    PauseOffscreen { EditorMarquee {} }
                    div { class: SECTION_STACK,
                        SectionHeading {
                            id: "editor-title",
                            title: "Connect Claude, Codex and Cursor",
                            lead: "One MCP server, one command to set it up.",
                            description: "Your editor searches, reads and installs what a screen needs.",
                            action: setup,
                        }
                        Reveal { is_large: true, EditorGrid {} }
                    }
                }
                div { class: SECTION, HomeFaq {} }
                PauseOffscreen { ClosingBand {} }
            }
            SiteFooter {}
        }
    }
}
