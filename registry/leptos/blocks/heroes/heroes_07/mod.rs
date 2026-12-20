pub mod data;
pub mod orbit;
pub mod prompt_box;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::wash::Wash;

use self::data::{HERO, apps};
use self::orbit::Orbit;
use self::prompt_box::PromptBox;

const STAGE: &str =
    "@container relative mt-10 h-[22rem] w-full max-w-3xl overflow-hidden @2xl:h-[28rem]";

const STAGE_FADE: &str =
    "[mask-image:linear-gradient(to_bottom,transparent,black_16%,black_84%,transparent)]";

/// The apps named in one sentence: commas, then `and` before the last.
fn spoken_apps_of(names: &[&str]) -> String {
    let Some((last, others)) = names.split_last() else {
        return String::new();
    };
    let listed = others.join(", ");
    format!("{listed} and {last}")
}

/// A centred title over a question box that types its own questions,
/// circled by the apps the assistant reads from.
#[component]
pub fn Heroes07() -> impl IntoView {
    let all_apps = apps();
    let app_names = all_apps.iter().map(|app| app.name);
    let app_names = app_names.collect::<Vec<&str>>();
    let spoken_apps = spoken_apps_of(&app_names);
    let stage_class = cn(&[STAGE, STAGE_FADE]);
    view! {
        <section class="@container">
            <div class="relative isolate overflow-x-clip">
                <Wash class="h-[28rem]" />
                <div class="mx-auto flex max-w-6xl flex-col items-center px-4 py-16 @2xl:px-6 @2xl:py-24">
                    <div class="flex max-w-3xl flex-col items-center gap-5 text-center">
                        <p class="text-primary-ink text-sm font-medium">{HERO.eyebrow}</p>
                        <h1 class="text-4xl font-semibold text-balance @2xl:text-5xl">
                            {HERO.title}
                        </h1>
                        <p class="text-muted-foreground max-w-xl text-base text-pretty">
                            {HERO.description}
                        </p>
                        <p class="sr-only">"Works with " {spoken_apps}</p>
                    </div>
                    <div class=stage_class>
                        <Orbit />
                        <div class="relative z-10 flex h-full items-center justify-center px-4">
                            <PromptBox />
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
