//! The marks of the clients, as `app/mcp/_components/client-marks.tsx`
//! draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CodeIcon;

use super::content::ClientMark;
use crate::components::lib::brand_logos::BrandLogo;

pub fn client_mark_of(mark: ClientMark) -> Element {
    match mark {
        ClientMark::Brand(brand) => rsx! {
            BrandLogo { brand }
        },
        ClientMark::Path {
            path,
            view_box,
            class,
        } => {
            let classes = cn(&["size-4 shrink-0 fill-current", class]);
            rsx! {
                svg { "viewBox": view_box, "aria-hidden": "true", class: classes,
                    path { "fill-rule": "evenodd", "clip-rule": "evenodd", "d": path }
                }
            }
        }
        ClientMark::Neutral => rsx! {
            CodeIcon {}
        },
    }
}
