use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ShuffleIcon;

use crate::components::ui::avatar_art::{ArtStyle, AvatarArt, FaceFeature, PALETTES};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::model::Editor;

const SWATCH: &str = "focus-visible:ring-ring/25 cursor-pointer rounded-full p-0.5 outline-none transition-[box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-95 motion-reduce:transition-none";

const PART: &str = "bg-foreground/[0.04] hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col rounded-lg px-3 py-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn ring_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "ring-primary ring-2";
    }
    "ring-0"
}

fn style_segments() -> Vec<Segment> {
    let styles = ArtStyle::ALL.into_iter();
    let segments = styles.map(|style| Segment::new(style.label(), style.label()));
    segments.collect()
}

#[component]
fn PaletteChoice(index: usize, editor: RwSignal<Editor>) -> impl IntoView {
    let is_chosen = Memo::new(move |_| editor.with(|editor| editor.draft.palette == index));
    let options =
        Signal::derive(move || editor.with(|editor| editor.draft.art().with_palette(index)));
    let name = PALETTES[index].name;
    view! {
        <button
            type="button"
            aria-label=format!("{name} colors")
            aria-pressed=move || is_chosen.get().to_string()
            on:click=move |_| editor.update(|editor| editor.change_palette(index))
            class=move || cn(&[SWATCH, ring_of(is_chosen.get())])
        >
            <AvatarArt options=options class="size-9" />
        </button>
    }
}

#[component]
fn FacePart(feature: FaceFeature, editor: RwSignal<Editor>) -> impl IntoView {
    let choice = move || editor.with(|editor| editor.choice_label(feature));
    view! {
        <button
            type="button"
            class=PART
            on:click=move |_| editor.update(|editor| editor.next_choice(feature))
        >
            <span class="text-muted-foreground text-xs">{feature.label()}</span>
            <span class="truncate text-[13px] font-medium">{choice}</span>
        </button>
    }
}

#[component]
pub fn Picture(editor: RwSignal<Editor>) -> impl IntoView {
    let options = Signal::derive(move || editor.with(|editor| editor.draft.art()));
    let style =
        Signal::derive(move || editor.with(|editor| editor.draft.style.label().to_string()));
    let has_face = Memo::new(move |_| editor.with(|editor| editor.draft.has_face()));
    let segments = Signal::derive(style_segments);
    let change_style = move |label: String| editor.update(|editor| editor.change_style(&label));
    let palettes = (0..PALETTES.len())
        .map(|index| view! { <PaletteChoice index=index editor=editor /> })
        .collect_view();
    let parts = move || {
        FaceFeature::ALL
            .into_iter()
            .map(|feature| view! { <FacePart feature=feature editor=editor /> })
            .collect_view()
    };
    view! {
        <section class="flex flex-col gap-4">
            <div class="flex items-center gap-4">
                <AvatarArt options=options label="Your picture" class="size-20 shrink-0" />
                <div class="flex min-w-0 flex-col items-start gap-2">
                    <div>
                        <h2 class="text-sm font-medium">"Picture"</h2>
                        <p class="text-muted-foreground text-xs">
                            "Shown next to everything you write."
                        </p>
                    </div>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_| editor.update(Editor::shuffle)
                    >
                        <ShuffleIcon />
                        "Try another"
                    </Button>
                </div>
            </div>
            <Segments
                label="Picture style"
                value=style
                segments=segments
                on_value_change=change_style
                class="max-w-full overflow-x-auto"
            />
            <div role="group" aria-label="Picture colors" class="flex flex-wrap gap-1.5">
                {palettes}
            </div>
            <Show when=move || has_face.get()>
                <div class="grid grid-cols-2 gap-2 @lg:grid-cols-3">{parts()}</div>
            </Show>
        </section>
    }
}
