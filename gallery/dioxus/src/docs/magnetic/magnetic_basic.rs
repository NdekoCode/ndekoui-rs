//! The first example of ndekoui's Magnetic page, as
//! `app/docs/magnetic/magnetic-basic.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::magnetic::Magnetic;
use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn MagneticBasic() -> Element {
    rsx! {
        Magnetic {
            Button { variant: ButtonVariant::Outline, "Request access" }
        }
    }
}
