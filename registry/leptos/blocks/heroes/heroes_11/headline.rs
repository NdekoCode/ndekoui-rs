use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BotIcon, Icon, IconProps, RouteIcon, ShieldCheckIcon};

use super::data::{MarkId, TOKENS, Token};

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

fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {
    if is_shown {
        return Some(text);
    }
    None
}

fn token_of((index, token): (i32, &'static Token)) -> impl IntoView + use<> {
    let text = text_when(index > 0, " ");
    let mark_tile = token.as_mark().map(|token| {
        let mark = token.mark;
        view! { <MarkTile mark=mark index=index /> }
    });
    let span = token.as_word().map(|token| {
        let style = delay_of(index);
        let class = cn(&["inline-block", LANDING]);
        view! { <span style=style class=class>{token.text}</span> }
    });
    view! {
        {text}
        {mark_tile}
        {span}
    }
}

#[component]
fn MarkTile(mark: MarkId, index: i32) -> impl IntoView {
    let glyph = mark_icon_of(mark);
    let style = delay_of(index);
    let class = cn(&[
        "keycap-3d relative -top-[0.04em] inline-flex size-[0.72em] items-center justify-center rounded-[0.22em] align-middle",
        LANDING,
    ]);
    let glyph_2 = glyph(
        IconProps::builder()
            .class("text-foreground/80 size-[0.42em]")
            .build(),
    );
    view! {
        <span class="sr-only">", "</span>
        <span aria-hidden="true" style=style class=class>{glyph_2}</span>
    }
}

#[component]
pub fn Headline() -> impl IntoView {
    let tokens = (0..).zip(TOKENS.iter()).map(token_of);
    let tokens = tokens.collect_view();
    view! { {tokens} }
}
