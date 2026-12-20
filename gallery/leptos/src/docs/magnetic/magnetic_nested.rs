//! The nested pull of ndekoui's Magnetic page, as
//! `app/docs/magnetic/magnetic-nested.tsx` draws it: the label moves
//! further than its button.

use leptos::prelude::*;
use ndekoui_leptos::motion::SpringOptions;

use crate::components::core::magnetic::{Magnetic, MagneticActionArea};
use crate::components::ui::button::{Button, ButtonVariant};

const PULL_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.1),
    ..SpringOptions::NONE
};

#[component]
pub fn MagneticNested() -> impl IntoView {
    view! {
        <Magnetic
            intensity=0.2
            spring_options=PULL_SPRING
            action_area=MagneticActionArea::Global
            range=200.0
        >
            <Button variant=ButtonVariant::Secondary>
                <Magnetic
                    intensity=0.1
                    spring_options=PULL_SPRING
                    action_area=MagneticActionArea::Global
                    range=200.0
                >
                    <span>"Request access"</span>
                </Magnetic>
            </Button>
        </Magnetic>
    }
}
