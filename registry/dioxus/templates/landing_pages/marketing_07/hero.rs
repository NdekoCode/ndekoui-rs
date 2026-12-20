use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

use super::coverflow::Coverflow;
use super::data::{FEED_ANCHOR, HERO, LAUNCH_ANCHOR};
use super::pop_shape::{PopShape, ShapeKind};

/// The opening: the launch's promise and its two actions settle in over
/// the coverflow of group cards, with a few flat shapes popping in around
/// them.
#[component]
pub fn Hero() -> Element {
    let launch_href = format!("#{LAUNCH_ANCHOR}");
    let feed_href = format!("#{FEED_ANCHOR}");
    rsx! {
        section { class: "relative overflow-x-clip px-4 pt-12 pb-12 @sm:px-6 @sm:pt-20 @5xl:px-8",
            PopShape {
                kind: ShapeKind::Circle,
                series: SeriesSlot::Two,
                class: "top-10 left-4 size-10 @3xl:top-16 @3xl:left-16 @3xl:size-16",
            }
            PopShape {
                kind: ShapeKind::Ring,
                series: SeriesSlot::Three,
                delay: 0.08,
                class: "top-24 right-4 size-12 @3xl:top-32 @3xl:right-20 @3xl:size-20",
            }
            PopShape {
                kind: ShapeKind::Square,
                series: SeriesSlot::Four,
                delay: 0.16,
                class: "bottom-48 left-6 size-8 rotate-12 @3xl:bottom-60 @3xl:left-24 @3xl:size-12",
            }
            Settle {
                is_shown: true,
                class: "relative mx-auto flex max-w-6xl flex-col items-center gap-10",
                div { class: "flex max-w-2xl flex-col items-center gap-5 text-center",
                    SettleItem {
                        p { class: "text-primary-ink text-xs font-medium", "{HERO.eyebrow}" }
                    }
                    SettleItem {
                        h1 { class: "text-4xl font-semibold text-balance @2xl:text-6xl",
                            "{HERO.title}"
                        }
                    }
                    SettleItem {
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{HERO.description}"
                        }
                    }
                    SettleItem {
                        div { class: "flex flex-wrap justify-center gap-2 pt-1",
                            Button { size: ButtonSize::Lg, href: launch_href,
                                "{HERO.primary_action}"
                                ArrowRightIcon {}
                            }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                href: feed_href,
                                "{HERO.secondary_action}"
                            }
                        }
                    }
                }
                SettleItem { class: "w-full", Coverflow {} }
            }
        }
    }
}
