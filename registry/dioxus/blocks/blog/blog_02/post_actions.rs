use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CheckIcon, LinkIcon, LinkedinBrandIcon, MailIcon, Share2Icon, TwitterXIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::data::POST;

/// Writes an email about the post, with its title and link. It takes the title and the link.
const SHARE_BY_EMAIL: &str = r#"
const [title, link] = await dioxus.recv();
const subject = encodeURIComponent(title);
const body = encodeURIComponent(link);
window.location.href = `mailto:?subject=${subject}&body=${body}`;
"#;

/// Shares the post on LinkedIn in a new tab. It takes the title and the link.
const SHARE_ON_LINKED_IN: &str = r#"
const [, link] = await dioxus.recv();
const url = encodeURIComponent(link);
window.open(`https://www.linkedin.com/sharing/share-offsite/?url=${url}`, "_blank", "noopener,noreferrer");
"#;

/// Shares the post on X in a new tab. It takes the title and the link.
const SHARE_ON_X: &str = r#"
const [title, link] = await dioxus.recv();
const url = encodeURIComponent(link);
const text = encodeURIComponent(title);
window.open(`https://x.com/intent/post?url=${url}&text=${text}`, "_blank", "noopener,noreferrer");
"#;

/// Runs a share script with the title and the link of the post. A script reaches the page, since
/// Dioxus desktop and mobile run Rust outside the webview.
fn share_with(source: &str) {
    let script = document::eval(source);
    let _ = script.send((POST.title, POST.link));
}

fn share_by_email(_: MouseEvent) {
    share_with(SHARE_BY_EMAIL);
}

fn share_on_linked_in(_: MouseEvent) {
    share_with(SHARE_ON_LINKED_IN);
}

fn share_on_x(_: MouseEvent) {
    share_with(SHARE_ON_X);
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn copy_icon_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "size-3.5" }
        };
    }
    rsx! {
        LinkIcon { class: "size-3.5" }
    }
}

/// Copies the link of the post, its icon and its label swapping while it says so, and shares the
/// post by email, on LinkedIn or on X.
#[component]
pub fn PostActions(
    is_link_copied: bool,
    is_copy_pressed: bool,
    on_copy: EventHandler<()>,
) -> Element {
    let pressed_look = pressed_quiet_of(is_copy_pressed);
    let copy_class = cn(&["w-[6.5rem]", pressed_look]);
    let icon_key = is_link_copied.to_string();
    let label = copy_label_of(is_link_copied);
    let share_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let share_class = cn(&[&share_look]);
    rsx! {
        div { class: "flex items-center gap-2",
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_copy.call(()),
                class: copy_class,
                Swap { swap_key: icon_key, {copy_icon_of(is_link_copied)} }
                Swap { swap_key: label, "{label}" }
            }
            DropdownMenu {
                DropdownMenuTrigger { class: share_class,
                    Share2Icon { class: "size-3.5" }
                    "Share"
                }
                DropdownMenuContent { align: Align::End, class: "min-w-44",
                    DropdownMenuItem { onclick: share_by_email,
                        MailIcon {}
                        "Email"
                    }
                    DropdownMenuItem { onclick: share_on_linked_in,
                        LinkedinBrandIcon {}
                        "LinkedIn"
                    }
                    DropdownMenuItem { onclick: share_on_x,
                        TwitterXIcon {}
                        "X"
                    }
                }
            }
        }
    }
}
