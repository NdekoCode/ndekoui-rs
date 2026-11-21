pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::kbd::Kbd;

use self::data::{FEATURES, SECTION};

/// A split heading above six short items, each led by a key cap icon tile, two
/// of them with their shortcut.
#[component]
pub fn Features02() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-12 sm:gap-16",
                div { class: "grid gap-4 md:grid-cols-2 md:items-end md:gap-12",
                    div { class: "flex flex-col gap-3",
                        p { class: "text-primary-ink text-xs font-medium", "{SECTION.eyebrow}" }
                        h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                            "{SECTION.title}"
                        }
                    }
                    p { class: "text-muted-foreground max-w-md text-base text-pretty md:justify-self-end",
                        "{SECTION.description}"
                    }
                }
                ul { class: "grid gap-x-10 gap-y-10 sm:grid-cols-2 lg:grid-cols-3",
                    for feature in FEATURES.iter() {
                        li {
                            key: "{feature.title}",
                            class: "flex flex-col gap-3",
                            div { class: "flex items-center gap-3",
                                span { class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg",
                                    {(feature.icon)(IconProps::default())}
                                }
                                h3 { class: "text-sm font-medium", "{feature.title}" }
                                if let Some(shortcut) = feature.shortcut {
                                    Kbd { class: "ms-auto",
                                        span { class: "sr-only", "Shortcut" }
                                        "{shortcut}"
                                    }
                                }
                            }
                            p { class: "text-muted-foreground text-[13px] leading-relaxed text-pretty",
                                "{feature.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}
