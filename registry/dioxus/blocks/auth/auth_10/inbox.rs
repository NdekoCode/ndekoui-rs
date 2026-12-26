use dioxus::prelude::*;
use ndekoui_dioxus::icons::{InboxIcon, UmbrellaIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Fold;

use super::data::{OLD_MAILS, PRODUCT_NAME, Stage};

const WINDOW: &str = "bg-card hairline-ring ring-border flex w-full max-w-lg flex-col overflow-hidden rounded-xl shadow-md shadow-black/5";

const ROW: &str = "flex items-center gap-3 px-4 py-3";

fn link_label_of(stage: Stage) -> &'static str {
    if stage == Stage::Done {
        return "Link already used";
    }
    "Choose a new password"
}

fn unread_of(stage: Stage) -> &'static str {
    if stage == Stage::Sent {
        return "1 unread";
    }
    "All read"
}

#[component]
pub fn InboxWindow(stage: Stage, email: String, on_open_link: EventHandler<()>) -> Element {
    let has_arrived = stage > Stage::Forgot;
    let is_live = stage == Stage::Sent;
    rsx! {
        section { class: WINDOW, aria_label: "Your inbox",
            div { class: "flex items-center gap-2 px-4 pt-4 pb-2",
                InboxIcon { class: "text-muted-foreground size-4" }
                h2 { class: "text-[13px] font-semibold", "Inbox" }
                span { aria_live: "polite", class: "text-muted-foreground ml-auto text-xs", {unread_of(stage)} }
            }
            Fold { open: has_arrived,
                article { class: "bg-primary/[0.05] flex flex-col gap-4 px-4 py-4",
                    div { class: "flex items-center gap-3",
                        span { "aria-hidden": "true", class: "keycap-3d text-primary-ink flex size-9 shrink-0 items-center justify-center rounded-lg",
                            UmbrellaIcon { class: "size-4" }
                        }
                        div { class: "min-w-0 flex-1",
                            p { class: "text-[13px] font-semibold", "{PRODUCT_NAME}" }
                            p { class: "text-muted-foreground truncate text-xs", "To {email}" }
                        }
                        span { class: "text-muted-foreground text-xs", "Just now" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        p { class: "text-sm font-semibold", "Choose a new password" }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "You asked to reset the password of your {PRODUCT_NAME} account. If it was someone else, you can ignore this email and nothing changes."
                        }
                    }
                    Button {
                        size: ButtonSize::Lg,
                        class: "w-fit",
                        disabled: !is_live,
                        onclick: move |_| on_open_link.call(()),
                        {link_label_of(stage)}
                    }
                }
            }
            ul { class: "hairline-divide-y divide-border",
                for mail in OLD_MAILS {
                    li { key: "{mail.subject}", class: ROW,
                        Avatar { seed: mail.sender }
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-[13px]", "{mail.sender}" }
                            p { class: "text-muted-foreground truncate text-xs", "{mail.subject}" }
                        }
                        span { class: "text-muted-foreground shrink-0 text-xs", "{mail.time}" }
                    }
                }
            }
        }
    }
}
