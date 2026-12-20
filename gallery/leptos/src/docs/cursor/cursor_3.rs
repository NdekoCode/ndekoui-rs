//! The preview of ndekoui's Cursor page, as `app/docs/cursor/cursor-3.tsx`
//! draws it: a card opens under the pointer over a line of text.

use leptos::prelude::*;
use ndekoui_leptos::icons::CompassIcon;
use ndekoui_leptos::motion::{Length, SpringOptions, Target, Transition};

use crate::components::core::cursor::{Cursor, CursorVariants};

const OPEN_SPRING: Transition = Transition::spring(0.3, 0.1);

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.01),
    ..SpringOptions::NONE
};

const CLOSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    scale: Some(0.3),
    ..Target::NONE
};

const OPEN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CURSOR_VARIANTS: CursorVariants = CursorVariants {
    initial: CLOSED,
    animate: OPEN,
    exit: CLOSED,
};

#[component]
pub fn Cursor3() -> impl IntoView {
    view! {
        <div>
            <div class="text-foreground p-4 text-sm font-medium">
                <Cursor
                    attach_to_parent=true
                    variants=CURSOR_VARIANTS
                    transition=OPEN_SPRING
                    class="overflow-hidden"
                    spring_config=FOLLOW_SPRING
                >
                    <div class="bg-info/10 flex size-40 flex-col justify-between rounded-lg p-3">
                        <span class="gem-plate grid size-8 place-items-center rounded-md [--gem:var(--info)]">
                            <CompassIcon class="size-4" />
                        </span>
                        <span class="flex flex-col">
                            <span class="text-foreground text-[13px] font-medium">"Vell Point"</span>
                            <span class="text-muted-foreground text-xs">
                                "Lighthouse trail, 6 km"
                            </span>
                        </span>
                    </div>
                </Cursor>
                "Lighthouse at Vell Point"
            </div>
        </div>
    }
}
