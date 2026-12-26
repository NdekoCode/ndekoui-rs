use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{DiceIcon, UndoIcon};

use crate::components::ui::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, FaceChoices, FaceFeature, PALETTES,
};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::art_option::{ArtOption, CARD};

const SEED: &str = "builder";

const TAB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/30 h-7 shrink-0 cursor-pointer rounded-md px-2.5 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] aria-selected:bg-card aria-selected:text-foreground aria-selected:hairline-ring aria-selected:ring-border";

const GROUND: &str = "hairline-ring ring-foreground/10 focus-visible:ring-ring/50 size-6 cursor-pointer rounded-full outline-none transition-[scale] duration-150 active:scale-90 focus-visible:ring-[3px] aria-pressed:ring-2 aria-pressed:ring-foreground/60";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    face: FaceChoices,
    palette: usize,
}

fn first_look() -> Look {
    let face = FaceChoices::default()
        .with(FaceFeature::Skin, 2)
        .with(FaceFeature::Hair, 1)
        .with(FaceFeature::HairColor, 1)
        .with(FaceFeature::Eyes, 0)
        .with(FaceFeature::Mouth, 0)
        .with(FaceFeature::Extra, 1);
    Look { face, palette: 0 }
}

fn drawn_look(number: usize) -> Look {
    let mut face = FaceChoices::default();
    for (index, feature) in FaceFeature::ALL.into_iter().enumerate() {
        let count = feature.choices().len();
        let choice = (number * (index * 2 + 3) + index) % count;
        face = face.with(feature, choice);
    }
    Look {
        face,
        palette: number % PALETTES.len(),
    }
}

fn art_of(look: Look) -> ArtOptions {
    let options = ArtOptions::new(SEED, ArtStyle::Face).with_face(look.face);
    options.with_palette(look.palette)
}

fn with_choice(look: Look, feature: FaceFeature, choice: usize) -> Look {
    Look {
        face: look.face.with(feature, choice),
        ..look
    }
}

fn ground_style_of(palette: &ArtPalette) -> String {
    let ground = palette.ground;
    format!("background:{ground}")
}

#[component]
pub fn AvatarGenerator02() -> impl IntoView {
    let look = RwSignal::new(first_look());
    let history = RwSignal::new(Vec::<Look>::new());
    let feature = RwSignal::new(FaceFeature::Hair);
    let number = RwSignal::new(1_usize);
    let options = Signal::derive(move || art_of(look.get()));
    let cannot_undo = Signal::derive(move || history.with(Vec::is_empty));
    let change = move |next: Look| {
        let before = look.get_untracked();
        if before == next {
            return;
        }
        history.update(|history| history.push(before));
        look.set(next);
    };
    let undo = move |_: ev::MouseEvent| {
        let before = history.try_update(Vec::pop).flatten();
        if let Some(before) = before {
            look.set(before);
        }
    };
    let draw = move |_: ev::MouseEvent| {
        let next = number.get_untracked() + 1;
        number.set(next);
        change(drawn_look(next));
    };
    let ground_view = move |(index, palette): (usize, &'static ArtPalette)| {
        let pick = move |_| {
            let current = look.get_untracked();
            change(Look {
                palette: index,
                ..current
            });
        };
        view! {
            <button
                type="button"
                aria-pressed=move || (look.get().palette == index).to_string()
                aria-label=palette.name
                class=GROUND
                style=ground_style_of(palette)
                on:click=pick
            ></button>
        }
    };
    let grounds = PALETTES.iter().enumerate().map(ground_view).collect_view();
    let tab_view = move |choice: FaceFeature| {
        view! {
            <button
                type="button"
                role="tab"
                aria-selected=move || (feature.get() == choice).to_string()
                class=TAB
                on:click=move |_| feature.set(choice)
            >
                {choice.label()}
            </button>
        }
    };
    let tabs = FaceFeature::ALL.into_iter().map(tab_view).collect_view();
    let choice_grid = move || {
        let shown = feature.get();
        let choice_view = move |(index, label): (usize, &'static &'static str)| {
            let options = Signal::derive(move || {
                let tried = with_choice(look.get(), shown, index);
                art_of(tried).with_shape(ArtShape::Rounded)
            });
            let is_selected = Signal::derive(move || look.get().face.of(shown, SEED) == index);
            let pick = move |_: ()| change(with_choice(look.get_untracked(), shown, index));
            view! {
                <ArtOption
                    options=options
                    label=*label
                    is_selected=is_selected
                    on_pick=pick
                    class="size-16"
                />
            }
        };
        let choices = shown.choices().iter().enumerate();
        view! {
            <div
                role="group"
                aria-label=shown.label()
                class="grid min-h-56 grid-cols-3 content-start gap-1 transition-opacity duration-150 starting:opacity-0"
            >
                {choices.map(choice_view).collect_view()}
            </div>
        }
    };
    view! {
        <section
            aria-label="Avatar builder"
            class=cn(
                &[CARD, "grid w-full max-w-2xl gap-1.5 p-1.5 sm:grid-cols-[15rem_1fr]"],
            )
        >
            <div class="bg-foreground/[0.03] flex flex-col items-center gap-5 rounded-lg px-4 py-6">
                <AvatarArt options=options label="Your avatar" class="size-36" />
                <div role="group" aria-label="Background" class="flex gap-2">
                    {grounds}
                </div>
                <div class="mt-auto flex gap-2">
                    <Button variant=ButtonVariant::Outline on_click=draw>
                        <DiceIcon />
                        "Surprise me"
                    </Button>
                    <Button variant=ButtonVariant::Ghost disabled=cannot_undo on_click=undo>
                        <UndoIcon />
                        "Undo"
                    </Button>
                </div>
            </div>
            <div class="flex min-w-0 flex-col gap-3 p-2">
                <div
                    role="tablist"
                    aria-label="Part of the face"
                    class="bg-foreground/[0.04] flex gap-0.5 overflow-x-auto rounded-lg p-0.5"
                >
                    {tabs}
                </div>
                {choice_grid}
            </div>
        </section>
    }
}
