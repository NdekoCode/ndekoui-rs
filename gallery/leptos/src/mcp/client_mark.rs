//! The marks of the clients, as `app/mcp/_components/client-marks.tsx`
//! draws them.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CodeIcon;

use super::content::ClientMark;
use crate::components::lib::brand_logos::BrandLogo;

pub fn client_mark_of(mark: ClientMark) -> AnyView {
    match mark {
        ClientMark::Brand(brand) => view! { <BrandLogo brand /> }.into_any(),
        ClientMark::Path {
            path,
            view_box,
            class,
        } => {
            let classes = cn(&["size-4 shrink-0 fill-current", class]);
            view! {
                <svg viewBox=view_box aria-hidden="true" class=classes>
                    <path fill-rule="evenodd" clip-rule="evenodd" d=path></path>
                </svg>
            }
            .into_any()
        }
        ClientMark::Neutral => view! { <CodeIcon /> }.into_any(),
    }
}
