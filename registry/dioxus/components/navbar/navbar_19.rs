use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronLeftIcon, HistoryIcon, MessageSquareTextIcon, UserRoundPlusIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

struct Collaborator {
    name: &'static str,
    is_online: bool,
}

const COLLABORATORS: [Collaborator; 3] = [
    Collaborator {
        name: "Kelly King",
        is_online: true,
    },
    Collaborator {
        name: "Martha Johnson",
        is_online: false,
    },
    Collaborator {
        name: "Linda Green",
        is_online: false,
    },
];

const HIDDEN_COLLABORATORS: i32 = 3;

fn presence_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Online";
    }
    "Offline"
}

fn presence_color_of(is_online: bool) -> &'static str {
    if is_online {
        return "bg-success";
    }
    "bg-muted-foreground"
}

/// A back link and title, document tools and the collaborators with their
/// presence.
#[component]
pub fn Navbar19() -> Element {
    let aria_label = format!("Show {} more collaborators", HIDDEN_COLLABORATORS);
    rsx! {
        header { class: "hairline-b border-border px-4 md:px-6",
            div { class: "flex h-16 items-center justify-between gap-4",
                div { class: "flex items-center gap-2",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Go back",
                        href: "#",
                        ChevronLeftIcon {
                        }
                    }
                    h1 { class: "text-sm font-medium", "Basic UI" }
                }
                div { class: "flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Show history",
                        class: "text-muted-foreground",
                        HistoryIcon {
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Open comments",
                        class: "text-muted-foreground",
                        MessageSquareTextIcon {
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_label: "Invite people",
                        class: "text-muted-foreground",
                        UserRoundPlusIcon {
                        }
                    }
                    ul { class: "ml-2 flex items-center gap-2 max-sm:hidden",
                        for collaborator in COLLABORATORS.iter() {
                            li {
                                key: "{collaborator.name}",
                                class: "relative flex",
                                Avatar {
                                    seed: "{collaborator.name}",
                                    role: "img",
                                    aria_label: "{collaborator.name}",
                                }
                                span {
                                    class: cn(
                                        &[
                                            "ring-background absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full ring-2",
                                            presence_color_of(collaborator.is_online),
                                        ],
                                    ),
                                    span { class: "sr-only",
                                        {presence_label_of(collaborator.is_online)}
                                    }
                                }
                            }
                        }
                        li { class: "flex",
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Icon,
                                aria_label,
                                class: "text-muted-foreground hover:text-foreground text-xs tabular-nums",
                                "+"
                                "{HIDDEN_COLLABORATORS}"
                            }
                        }
                    }
                }
            }
        }
    }
}
