use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::HeartIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::Track;
use super::store::{Store, act};

const SWAP: &str =
    "grid size-4 place-items-center [&>span]:col-start-1 [&>span]:row-start-1 [&_svg]:size-full";

const GLYPH: &str = "flex size-full transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong) motion-reduce:transition-opacity";

fn glyph_look_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "scale-[0.6] opacity-0 blur-[2px]"
}

#[component]
pub fn GlyphSwap(
    #[prop(into)] is_on: Signal<bool>,
    #[prop(into)] on: ViewFn,
    #[prop(into)] off: ViewFn,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[SWAP, &caller_classes])
    };
    view! {
        <span aria-hidden="true" class=classes>
            <span class=move || cn(&[GLYPH, glyph_look_of(is_on.get())])>{on.run()}</span>
            <span class=move || cn(&[GLYPH, glyph_look_of(!is_on.get())])>{off.run()}</span>
        </span>
    }
}

fn like_label_of(is_liked: bool, title: &str) -> String {
    if is_liked {
        return format!("Remove {title} from liked songs");
    }
    format!("Add {title} to liked songs")
}

#[component]
pub fn LikeButton(
    store: Store,
    track: &'static Track,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_liked = Memo::new(move |_| store.with(|player| player.is_liked(track.id)));
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[
            "text-muted-foreground aria-pressed:text-primary-ink rounded-full",
            &caller_classes,
        ])
    });
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=classes
            attr:aria-label=move || like_label_of(is_liked.get(), track.title)
            attr:aria-pressed=move || is_liked.get().to_string()
            on_click=move |_: ev::MouseEvent| act(store, |player| player.toggle_like(track.id))
        >
            <GlyphSwap
                is_on=is_liked
                on=|| view! { <HeartIcon fill="currentColor" /> }
                off=|| view! { <HeartIcon /> }
            />
        </Button>
    }
}

#[component]
pub fn EmptyNote(
    title: &'static str,
    line: &'static str,
    #[prop(into)] icon: ViewFn,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-1 px-6 py-14 text-center">
            <span class="keycap-3d text-muted-foreground mb-2 grid size-9 place-items-center rounded-lg">
                {icon.run()}
            </span>
            <p class="text-sm font-medium">{title}</p>
            <p class="text-muted-foreground max-w-xs text-[13px]">{line}</p>
        </div>
    }
}
