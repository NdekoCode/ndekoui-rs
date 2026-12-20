use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, MouseEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, SpringOptions, Target, Transition, listen, use_presence,
    use_spring_follow,
};
use ndekoui_leptos::use_prefers_reduced_motion;

/// How the cursor looks as it comes in, while it shows and as it leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

/// Without variants, the cursor shows and hides at once.
const NO_VARIANTS: CursorVariants = CursorVariants {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target::NONE,
};

/// As quick as a spring goes: the cursor stays under the pointer.
const TIGHT_SPRING: SpringOptions = SpringOptions {
    duration: Some(0.0),
    ..SpringOptions::NONE
};

/// motion's own easing, for a cursor given no transition.
const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const CURSOR_CLASS: &str = "pointer-events-none fixed top-0 left-0 z-50";

/// A look without its scale and its height, which reduced motion drops.
fn faded(look: Target) -> Target {
    Target {
        scale: None,
        height: None,
        ..look
    }
}

fn variants_of(variants: Option<CursorVariants>, reduces_motion: bool) -> CursorVariants {
    let variants = variants.unwrap_or(NO_VARIANTS);
    if !reduces_motion {
        return variants;
    }
    CursorVariants {
        initial: faded(variants.initial),
        animate: faded(variants.animate),
        exit: faded(variants.exit),
    }
}

fn motion_of(variants: CursorVariants, transition: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

/// The transform motion writes: the pointer's place, left out at 0, then
/// the half of itself the cursor steps back.
fn transform_of(x: f64, y: f64) -> String {
    let mut parts = Vec::new();
    if x != 0.0 {
        parts.push(format!("translateX({x}px)"));
    }
    if y != 0.0 {
        parts.push(format!("translateY({y}px)"));
    }
    parts.push("translateX(-50%)".to_string());
    parts.push("translateY(-50%)".to_string());
    parts.join(" ")
}

fn set_cursor(element: &HtmlElement, cursor: &str) {
    let style = HtmlElement::style(element);
    let _ = style.set_property("cursor", cursor);
}

fn set_page_cursor(cursor: &str) {
    if let Some(body) = document().body() {
        set_cursor(&body, cursor);
    }
}

fn page_cursor_of(attach_to_parent: bool) -> &'static str {
    if attach_to_parent {
        return "auto";
    }
    "none"
}

fn side_of(side: Result<leptos::wasm_bindgen::JsValue, leptos::wasm_bindgen::JsValue>) -> f64 {
    let side = side.ok();
    let length = side.and_then(|side| side.as_f64());
    length.unwrap_or_default()
}

/// Your own content in place of the pointer, following it on a spring:
/// over the whole page, or only over the element around it. Under reduced
/// motion it stays right under the pointer, and only fades in and out.
#[component]
pub fn Cursor(
    children: ChildrenFn,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The spring the cursor follows the pointer on.
    #[prop(default = TIGHT_SPRING)]
    spring_config: SpringOptions,
    /// Shows the cursor only over the element around it.
    #[prop(optional)]
    attach_to_parent: bool,
    /// How the cursor comes in and leaves.
    #[prop(optional)]
    transition: Option<Transition>,
    /// How the cursor looks as it comes in, while it shows and as it
    /// leaves.
    #[prop(optional)]
    variants: Option<CursorVariants>,
    /// Called with the pointer's place in the window each time it moves.
    #[prop(into, optional)]
    on_position_change: Option<Callback<(f64, f64)>>,
) -> impl IntoView {
    let cursor = NodeRef::<Div>::new();
    let is_visible = RwSignal::new(!attach_to_parent);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_config);
    let y = use_spring_follow(0.0, spring_config);
    let transition = transition.unwrap_or(DEFAULT_TRANSITION);
    let motion = Signal::derive(move || {
        let variants = variants_of(variants, prefers_reduced_motion.get());
        motion_of(variants, transition)
    });
    let presence = use_presence(is_visible, motion);
    let move_to = move |pointer_x: f64, pointer_y: f64| {
        if prefers_reduced_motion.get_untracked() {
            x.jump(pointer_x);
            y.jump(pointer_y);
            return;
        }
        x.aim(pointer_x);
        y.aim(pointer_y);
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let window = window();
        let width = side_of(window.inner_width());
        let height = side_of(window.inner_height());
        move_to(width / 2.0, height / 2.0);
        let page_cursor = page_cursor_of(attach_to_parent);
        set_page_cursor(page_cursor);
        listen(&document(), "mousemove", move |event: MouseEvent| {
            let pointer_x = f64::from(event.client_x());
            let pointer_y = f64::from(event.client_y());
            move_to(pointer_x, pointer_y);
            if let Some(on_position_change) = on_position_change {
                on_position_change.run((pointer_x, pointer_y));
            }
        });
        on_cleanup(move || {
            if !attach_to_parent {
                set_page_cursor("auto");
            }
        });
    });
    Effect::new(move |_| {
        if !attach_to_parent {
            return;
        }
        let Some(cursor) = cursor.get() else {
            return;
        };
        let Some(parent) = cursor.parent_element() else {
            return;
        };
        let parent: HtmlElement = parent.unchecked_into();
        let entered = parent.clone();
        let left = parent.clone();
        listen(&parent, "mouseenter", move |_: MouseEvent| {
            set_cursor(&entered, "none");
            is_visible.set(true);
        });
        listen(&parent, "mouseleave", move |_: MouseEvent| {
            set_cursor(&left, "auto");
            is_visible.set(false);
        });
    });
    let cursor_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CURSOR_CLASS, &caller_class])
    };
    let cursor_style = move || {
        let transform = transform_of(x.get(), y.get());
        format!("transform:{transform}")
    };

    view! {
        <div node_ref=cursor class=cursor_class style=cursor_style>
            <Show when=move || presence.is_mounted()>
                <div style=move || presence.style() node_ref=presence.node()>
                    {children()}
                </div>
            </Show>
        </div>
    }
}
