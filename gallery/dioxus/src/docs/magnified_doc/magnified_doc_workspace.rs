//! The workspace of ndekoui's Magnified doc page, as
//! `app/docs/magnified-doc/magnified-doc-workspace.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CalendarIcon, FileTextIcon, HeadphonesIcon, ImageIcon, InboxIcon};

use crate::components::core::magnified_doc::{
    MagnifiedDoc, MagnifiedDocDock, MagnifiedDocImage, MagnifiedDocItem, MagnifiedDocPanel,
    MagnifiedDocStage,
};
use crate::components::ui::avatar::Avatar;

struct Message {
    from: &'static str,
    subject: &'static str,
    time: &'static str,
}

const MESSAGES: [Message; 3] = [
    Message {
        from: "Ines Laurent",
        subject: "Cabin list for the coast trip",
        time: "09:12",
    },
    Message {
        from: "Tomas Reyes",
        subject: "Ferry times changed on Friday",
        time: "08:40",
    },
    Message {
        from: "Amara Diallo",
        subject: "Photos from the north ridge",
        time: "Mon",
    },
];

const AGENDA: [(&str, &str); 3] = [
    ("08:30", "Leave the harbour"),
    ("12:00", "Lunch at the ridge hut"),
    ("18:45", "Sunset at the dunes"),
];

const PANEL: &str = "flex h-full flex-col gap-4 p-6 pb-28";

const PANEL_TITLE: &str = "text-foreground text-sm font-medium";

const PACKING_NOTES: &str = "Two warm layers for the ridge, the evenings drop to 9 degrees. The last ferry leaves at 20:10, so dinner stays near the harbour. Bring the long lens for the dunes.";

/// The track that plays.
#[component]
fn NowPlaying() -> Element {
    rsx! {
        div { class: PANEL,
            span { class: PANEL_TITLE, "Now playing" }
            div { class: "flex items-center gap-3",
                span { class: "keycap-3d grid size-12 place-items-center rounded-lg",
                    HeadphonesIcon { class: "size-5" }
                }
                span { class: "flex flex-col",
                    span { class: "text-foreground text-[13px] font-medium", "Coastline, side B" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "Track 4 of 9" }
                }
            }
        }
    }
}

/// The dock of the workspace's apps.
#[component]
fn AppDock() -> Element {
    rsx! {
        MagnifiedDocDock { aria_label: "Apps",
            MagnifiedDocItem { value: "inbox", label: "Inbox", InboxIcon {} }
            MagnifiedDocItem { value: "calendar", label: "Calendar", CalendarIcon {} }
            MagnifiedDocItem { value: "notes", label: "Notes", FileTextIcon {} }
            MagnifiedDocItem { value: "photos", label: "Photos", ImageIcon {} }
            MagnifiedDocItem { value: "music", label: "Music", HeadphonesIcon {} }
        }
    }
}

/// The messages of the inbox.
#[component]
fn Inbox() -> Element {
    rsx! {
        div { class: PANEL,
            span { class: PANEL_TITLE, "Inbox" }
            ul { class: "flex flex-col gap-3",
                for message in &MESSAGES {
                    li { key: "{message.subject}", class: "flex items-center gap-3",
                        Avatar { seed: message.from }
                        span { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "text-foreground truncate text-[13px] font-medium",
                                {message.subject}
                            }
                            span { class: "text-muted-foreground text-xs", {message.from} }
                        }
                        span { class: "text-muted-foreground text-xs tabular-nums", {message.time} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MagnifiedDocWorkspace() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl px-4 py-8",
            MagnifiedDoc { default_value: "inbox",
                MagnifiedDocStage { class: "bg-card hairline-ring ring-border aspect-auto h-96 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    MagnifiedDocPanel { value: "inbox", Inbox {} }
                    MagnifiedDocPanel { value: "calendar",
                        div { class: PANEL,
                            span { class: PANEL_TITLE, "Saturday, 14 June" }
                            ul { class: "flex flex-col gap-2",
                                for (time , title) in AGENDA {
                                    li {
                                        key: "{title}",
                                        class: "bg-foreground/[0.04] flex items-center gap-3 rounded-lg px-3 py-2",
                                        span { class: "text-muted-foreground w-12 text-xs tabular-nums",
                                            {time}
                                        }
                                        span { class: "text-foreground text-[13px]", {title} }
                                    }
                                }
                            }
                        }
                    }
                    MagnifiedDocPanel { value: "notes",
                        div { class: PANEL,
                            span { class: PANEL_TITLE, "Packing notes" }
                            p { class: "text-muted-foreground max-w-prose text-[13px] leading-relaxed",
                                {PACKING_NOTES}
                            }
                        }
                    }
                    MagnifiedDocImage {
                        value: "photos",
                        src: "/images/scenes/scene-03.svg",
                        alt: "The north ridge at midday",
                    }
                    MagnifiedDocPanel { value: "music", NowPlaying {} }
                }
                AppDock {}
            }
        }
    }
}
