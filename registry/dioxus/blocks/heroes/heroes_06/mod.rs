pub mod data;
pub mod install_chip;
pub mod live_run;
pub mod run_script;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, ChevronRightIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_rotate::WordRotate;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;
use self::install_chip::InstallChip;
use self::live_run::LiveRun;

/// How long each last word of the title stays before the next one turns
/// in, in seconds.
const WORD_INTERVAL_S: f64 = 2.8;

const ANNOUNCEMENT_LINK: &str = "group bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 inline-flex max-w-full items-center gap-2 rounded-full py-1 ps-1 pe-3 text-xs font-medium transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const ANNOUNCEMENT_CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) group-hover:translate-x-0.5";

fn title_words() -> Vec<String> {
    let words = HERO.title_words.iter().map(|word| word.to_string());
    words.collect()
}

/// A hero whose last word of the title turns over on a drum, beside a small
/// run of the agent whose plan ticks while two tools are called, with the
/// install command to copy.
#[component]
pub fn Heroes06() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();

    rsx! {
        section { class: "@container",
            div { class: "mx-auto grid max-w-6xl items-center gap-12 px-4 py-16 @2xl:px-6 @2xl:py-24 @4xl:grid-cols-[minmax(0,1fr)_24rem] @4xl:gap-16",
                div { class: "flex min-w-0 flex-col items-start gap-6",
                    a {
                        href: HERO.announcement.href,
                        class: ANNOUNCEMENT_LINK,
                        Badge { class: "rounded-full", "{HERO.announcement.label}" }
                        span { class: "truncate", "{HERO.announcement.text}" }
                        ChevronRightIcon { class: ANNOUNCEMENT_CHEVRON }
                    }
                    h1 { class: "text-4xl font-semibold text-balance @2xl:text-5xl",
                        "{HERO.title_start} "
                        span { class: "text-primary-ink block",
                            WordRotate {
                                words: title_words(),
                                interval: WORD_INTERVAL_S,
                                paused: should_reduce_motion(),
                                accessible_text: HERO.title_spoken,
                            }
                        }
                    }
                    p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                        "{HERO.description}"
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button { size: ButtonSize::Lg, href: "#",
                            "{HERO.primary_action}"
                            ArrowRightIcon {}
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: "#",
                            "{HERO.secondary_action}"
                        }
                    }
                    InstallChip { command: HERO.command }
                }
                LiveRun {}
            }
        }
    }
}
