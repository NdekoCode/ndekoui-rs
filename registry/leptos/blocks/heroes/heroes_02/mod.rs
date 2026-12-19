pub mod board_stage;
pub mod data;

use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::board_stage::BoardStage;
use self::data::HERO;

/// A centred title and two actions over a planning board whose card moves
/// from lane to lane, and a rule that posts once it reaches Done.
#[component]
pub fn Heroes02() -> impl IntoView {
    view! {
        <section class="px-4 pt-16 pb-12 sm:px-6 sm:pt-24 sm:pb-16 lg:px-8">
            <div class="mx-auto flex max-w-3xl flex-col items-center gap-5 text-center">
                <p class="text-primary-ink text-xs font-medium">{HERO.eyebrow}</p>
                <h1 class="text-4xl font-semibold text-balance sm:text-5xl">{HERO.title}</h1>
                <p class="text-muted-foreground max-w-xl text-base text-pretty">
                    {HERO.description}
                </p>
                <div class="flex flex-wrap justify-center gap-2 pt-1">
                    <Button size=ButtonSize::Lg href="#">
                        {HERO.primary_action}
                        <ArrowRightIcon />
                    </Button>
                    <Button size=ButtonSize::Lg variant=ButtonVariant::Outline href="#">
                        {HERO.secondary_action}
                    </Button>
                </div>
            </div>
            <div class="mx-auto mt-12 max-w-5xl sm:mt-16">
                <BoardStage />
            </div>
        </section>
    }
}
