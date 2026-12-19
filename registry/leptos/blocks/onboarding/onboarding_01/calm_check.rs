use leptos::prelude::*;
use leptos::svg::Path;
use ndekoui_leptos::use_prefers_reduced_motion;

const CHECK_PATH: &str = "M2.6 6.4 4.9 8.7 9.5 3.6";

/// The stroke's dashes at `pathLength: 0`, as motion writes them.
const NOT_DRAWN: &str = "0 1";

/// The stroke's dashes at `pathLength: 1`.
const DRAWN: &str = "1 1";

/// `DRAW`: the stroke draws in 320ms after 100ms, on `EASE_OUT_STRONG`.
const DRAW: &str = "transition: stroke-dasharray 320ms cubic-bezier(0.23, 1, 0.32, 1) 100ms";

/// Where the stroke stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    NotDrawn,
    Drawing,
    Drawn,
}

/// Reduced motion shows the stroke drawn from the start.
fn first_look_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::Drawn;
    }
    Look::NotDrawn
}

fn dash_array_of(look: Look) -> &'static str {
    if look == Look::NotDrawn {
        return NOT_DRAWN;
    }
    DRAWN
}

fn stroke_style_of(look: Look) -> Option<&'static str> {
    if look == Look::Drawing {
        return Some(DRAW);
    }
    None
}

/// The larger mark of the message that says every step is done. Its stroke
/// draws itself when it mounts; reduced motion shows it drawn.
#[component]
pub fn CalmCheck() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first_look = first_look_of(should_reduce_motion.get_untracked());
    let look = RwSignal::new(first_look);
    let path = NodeRef::<Path>::new();
    // Effects run after mount, and never on the server. Reading the stroke's
    // box makes the page take its first look, so the next one moves from it.
    Effect::new(move |_| {
        let Some(element) = path.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            look.set(Look::Drawn);
            return;
        }
        let _ = element.get_bounding_client_rect();
        look.set(Look::Drawing);
    });
    let dash_array = move || dash_array_of(look.get());
    let stroke_style = move || stroke_style_of(look.get());
    view! {
        <span class="bg-success/10 text-success-foreground flex size-10 shrink-0 items-center justify-center rounded-full">
            <svg aria-hidden="true" viewBox="0 0 12 12" class="size-5">
                <path
                    node_ref=path
                    d=CHECK_PATH
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.4"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    pathLength="1"
                    stroke-dashoffset="0"
                    stroke-dasharray=dash_array
                    style=stroke_style
                ></path>
            </svg>
        </span>
    }
}
