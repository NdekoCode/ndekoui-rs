use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use super::data::{EmptyPage as EmptyPageCopy, NavItem};

/// A page the template leaves empty: its icon, and what belongs on it.
#[component]
pub fn EmptyPage(item: &'static NavItem, page: EmptyPageCopy) -> Element {
    let props = IconProps {
        class: Some("size-5".to_string()),
        ..IconProps::default()
    };
    let glyph = (item.icon)(props);
    rsx! {
        div { class: "flex flex-col items-center gap-3 px-4 py-24 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg",
                {glyph}
            }
            div { class: "flex flex-col gap-1",
                h1 { class: "text-sm font-medium text-balance", "{page.title}" }
                p { class: "text-muted-foreground max-w-xs text-[13px] text-balance",
                    "{page.line}"
                }
            }
        }
    }
}
