use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, CopyPlusIcon, PenIcon, Trash2Icon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Shot, alt_of, ratio_class_of, ratio_label_of};
use super::panel::ENTER;
use super::picture::Picture;

const PANEL: &str = "bg-card hairline-ring ring-border flex min-w-0 flex-col gap-4 rounded-xl p-4";

fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "Kept";
    }
    "Keep picture"
}

fn keep_variant_of(is_kept: bool) -> ButtonVariant {
    if is_kept {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn picture_class_of(ratio: &str) -> String {
    cn(&["w-full rounded-lg", ratio_class_of(ratio)])
}

#[component]
pub fn Detail(
    shot: Shot,
    is_busy: Signal<bool>,
    #[prop(into)] on_keep: Callback<()>,
    #[prop(into)] on_vary: Callback<()>,
    #[prop(into)] on_reuse: Callback<()>,
    #[prop(into)] on_remove: Callback<()>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let alt = alt_of(&shot);
    let picture_class = picture_class_of(&shot.ratio);
    let shape = ratio_label_of(&shot.ratio);
    let is_kept = shot.is_kept;
    let keep = move |_: ev::MouseEvent| on_keep.run(());
    let vary = move |_: ev::MouseEvent| on_vary.run(());
    let reuse = move |_: ev::MouseEvent| on_reuse.run(());
    let remove = move |_: ev::MouseEvent| on_remove.run(());
    let close = move |_: ev::MouseEvent| on_close.run(());
    view! {
        <section aria-label="Picture" class=cn(&[PANEL, ENTER])>
            <div class="flex items-center justify-between gap-2">
                <h2 class="text-[13px] font-medium">{format!("Picture {}", shot.id + 1)}</h2>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    attr:aria-label="Close the picture"
                    on_click=close
                >
                    <XIcon />
                </Button>
            </div>
            <Picture seed=shot.seed label=alt class=picture_class />
            <p class="text-[13px] text-pretty">{shot.prompt}</p>
            <dl class="grid grid-cols-[4rem_minmax(0,1fr)] gap-y-1 text-xs">
                <dt class="text-muted-foreground">"Style"</dt>
                <dd>{shot.style}</dd>
                <dt class="text-muted-foreground">"Shape"</dt>
                <dd>{shape}</dd>
                <dt class="text-muted-foreground">"Seed"</dt>
                <dd class="tabular-nums">{shot.seed}</dd>
            </dl>
            <div class="grid grid-cols-2 gap-1.5">
                <Button
                    variant=keep_variant_of(is_kept)
                    attr:aria-pressed=is_kept.to_string()
                    on_click=keep
                >
                    <BookmarkIcon />
                    {keep_label_of(is_kept)}
                </Button>
                <Button variant=ButtonVariant::Outline disabled=is_busy on_click=vary>
                    <CopyPlusIcon />
                    "Draw variations"
                </Button>
                <Button variant=ButtonVariant::Ghost on_click=reuse>
                    <PenIcon />
                    "Reuse the text"
                </Button>
                <Button variant=ButtonVariant::Ghost on_click=remove>
                    <Trash2Icon />
                    "Remove"
                </Button>
            </div>
        </section>
    }
}
