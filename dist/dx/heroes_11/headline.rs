use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BotIcon, Icon, IconProps, RouteIcon, ShieldCheckIcon};

use super::data::{MarkId, TOKENS};

const STAGGER_MS: i32 = 70;

pub const LANDING: &str = "transition-[opacity,translate,filter] duration-700 ease-(--ease-out-strong) starting:opacity-0 motion-safe:starting:translate-y-3 motion-safe:starting:blur-sm";

pub fn delay_of(index: i32) -> String {
    format!("transition-delay:{}ms", index * STAGGER_MS)
}

fn mark_icon_of(mark_id: MarkId) -> Icon {
    match mark_id {
        MarkId::Plan => RouteIcon,
        MarkId::Agent => BotIcon,
        MarkId::Review => ShieldCheckIcon,
    }
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

#[component]
fn MarkTile(mark: MarkId, index: i32) -> Element {
    let glyph = mark_icon_of(mark);
    let style = delay_of(index);
    let class = cn(&[
        "keycap-3d relative -top-[0.04em] inline-flex size-[0.72em] items-center justify-center rounded-[0.22em] align-middle",
        LANDING,
    ]);
    rsx! {
        span { class: "sr-only", ", " }
        span { aria_hidden: "true", style, class,
            {
                glyph(IconProps {
                    class: Some("text-foreground/80 size-[0.42em]".to_string()),
                    ..Default::default()
                })
            }
        }
    }
}

#[component]
pub fn Headline() -> Element {
    rsx! {
        for (index, token) in (0..).zip(TOKENS.iter()) {
            Fragment { key: "{token.id()}",
                {text_when(index > 0, " ")}
                if let Some(token) = token.as_mark() {
                    MarkTile { mark: token.mark, index }
                }
                if let Some(token) = token.as_word() {
                    span {
                        style: delay_of(index),
                        class: cn(&["inline-block", LANDING]),
                        "{token.text}"
                    }
                }
            }
        }
    }
}
