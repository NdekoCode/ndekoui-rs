use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, DiceIcon, RedoIcon, UndoIcon};

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Studio, greeting_of, keep_label_of};

const LAYER: &str = "col-start-1 row-start-1 size-full transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-none";

fn kept_ink_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "text-primary-ink";
    }
    ""
}

#[component]
fn InUse(art: Signal<ArtOptions>) -> impl IntoView {
    let greeting = move || art.with(|art| greeting_of(&art.seed));
    view! {
        <div class="hidden items-center gap-6 @3xl:flex">
            <AvatarArt options=art class="size-14" />
            <AvatarArt options=art class="size-9" />
            <AvatarArt options=art class="size-6" />
            <div class="flex items-end gap-2">
                <AvatarArt options=art class="size-7" />
                <p class="bg-card hairline-ring ring-border max-w-48 truncate rounded-xl px-3 py-1.5 text-[13px]">
                    {greeting}
                </p>
            </div>
        </div>
    }
}

#[component]
pub fn Stage(studio: RwSignal<Studio>) -> impl IntoView {
    let art = Signal::derive(move || studio.with(Studio::art));
    let cannot_undo = Signal::derive(move || !studio.with(Studio::can_undo));
    let cannot_redo = Signal::derive(move || !studio.with(Studio::can_redo));
    let is_kept = Signal::derive(move || studio.with(Studio::is_kept));
    let label = Signal::derive(move || art.with(|art| format!("Avatar of {}", art.seed)));
    let kept_class = Signal::derive(move || cn(&["size-4", kept_ink_of(is_kept.get())]));
    view! {
        <section
            aria-label="Preview"
            class="flex min-h-0 flex-1 flex-col items-center justify-center gap-4 p-3 @3xl:gap-8 @3xl:p-6"
        >
            <div class="grid size-40 shrink-0 @sm:size-48 @3xl:size-72">
                <AvatarArt options=art label=label class=LAYER />
            </div>
            <div
                role="toolbar"
                aria-label="Avatar"
                class="bg-card hairline-ring ring-border flex items-center gap-0.5 rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=cannot_undo
                    attr:aria-label="Undo"
                    on_click=move |_| studio.update(Studio::undo)
                >
                    <UndoIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=cannot_redo
                    attr:aria-label="Redo"
                    on_click=move |_| studio.update(Studio::redo)
                >
                    <RedoIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-keyshortcuts="R"
                    on_click=move |_| studio.update(Studio::roll)
                >
                    <DiceIcon />
                    "Surprise me"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_kept
                    attr:aria-keyshortcuts="S"
                    on_click=move |_| studio.update(Studio::keep)
                >
                    <BookmarkIcon class=kept_class />
                    {move || keep_label_of(is_kept.get())}
                </Button>
            </div>
            <InUse art=art />
        </section>
    }
}
