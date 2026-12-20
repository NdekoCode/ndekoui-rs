pub mod data;
pub mod product_view;
pub mod tilt_frame;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::HERO;
use self::product_view::ProductView;
use self::tilt_frame::TiltFrame;

/// The stretch of scroll, past the top of the hero, that lays the product
/// view flat.
const FLATTEN_SPAN_PX: f64 = 240.0;

/// 0 while the top of the hero meets the top of the page, 1 once the page
/// scrolled `FLATTEN_SPAN_PX` past it.
fn progress_of(section_top: f64) -> f64 {
    let scrolled = -section_top;
    let progress = scrolled / FLATTEN_SPAN_PX;
    progress.clamp(0.0, 1.0)
}

/// A centred title and two actions over the product itself, tilted back
/// in 3D and laid flat as the page scrolls, playing its own demonstration.
#[component]
pub fn Heroes05() -> impl IntoView {
    let section_ref = NodeRef::<html::Section>::new();
    let progress = RwSignal::new(0.0_f64);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let measure = move || {
            let Some(section) = section_ref.get_untracked() else {
                return;
            };
            let rect = section.get_bounding_client_rect();
            let next = progress_of(rect.top());
            progress.set(next);
        };
        measure();
        let on_scroll = window_event_listener(ev::scroll, move |_| measure());
        on_cleanup(move || on_scroll.remove());
    });
    let progress = Signal::from(progress);
    view! {
        <section node_ref=section_ref class="@container overflow-x-clip">
            <div class="mx-auto flex max-w-6xl flex-col items-center px-4 py-16 @2xl:px-6 @2xl:py-24">
                <div class="flex max-w-3xl flex-col items-center gap-5 text-center">
                    <p class="text-primary-ink text-sm font-medium">{HERO.eyebrow}</p>
                    <h1 class="text-4xl font-semibold text-balance @2xl:text-5xl">{HERO.title}</h1>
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
                <div class="mt-12 w-full max-w-5xl @2xl:mt-16">
                    <TiltFrame progress=progress>
                        <ProductView />
                    </TiltFrame>
                </div>
            </div>
        </section>
    }
}
