use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;
use ndekoui_leptos::visibility::use_seen;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::HERO;

/// The opening screen: the promise, and the two ways in.
#[component]
pub fn Hero() -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let is_shown = use_seen(node);

    view! {
        <section
            id="hero"
            class="flex min-h-[calc(100svh-5.5rem)] items-center px-4 py-16 sm:px-6 sm:py-24 lg:px-8"
        >
            <div node_ref=node class="mx-auto w-full max-w-3xl">
                <Settle is_shown=is_shown class="flex flex-col items-center gap-6 text-center">
                    <SettleItem>
                        <Badge variant=BadgeVariant::Secondary class="text-muted-foreground h-6 px-2">
                            {HERO.eyebrow}
                        </Badge>
                    </SettleItem>
                    <SettleItem>
                        <h1 class="text-4xl font-semibold text-balance sm:text-5xl lg:text-6xl">
                            {HERO.title}
                        </h1>
                    </SettleItem>
                    <SettleItem>
                        <p class="text-muted-foreground mx-auto max-w-xl text-base text-pretty">
                            {HERO.description}
                        </p>
                    </SettleItem>
                    <SettleItem class="flex flex-wrap justify-center gap-2 pt-1">
                        <Button size=ButtonSize::Lg href=HERO.primary_href>
                            {HERO.primary_action}
                            <ArrowRightIcon />
                        </Button>
                        <Button
                            size=ButtonSize::Lg
                            variant=ButtonVariant::Outline
                            href=HERO.secondary_href
                        >
                            {HERO.secondary_action}
                        </Button>
                    </SettleItem>
                </Settle>
            </div>
        </section>
    }
}
