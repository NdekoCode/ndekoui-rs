use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, MouseEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{SpringOptions, listen, use_spring_follow};
use ndekoui_leptos::use_prefers_reduced_motion;

/// Without a bounce, the light settles under the pointer without passing it.
const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.0),
    ..SpringOptions::NONE
};

const LIGHT_CLASS: &str = "pointer-events-none absolute rounded-full bg-[radial-gradient(circle_at_center,var(--tw-gradient-stops),transparent_80%)] blur-xl transition-opacity duration-200";

const LIGHT_COLORS: &str = "from-foreground/20 via-foreground/10 to-foreground/5";

fn visibility_of(is_hovered: bool) -> &'static str {
    if is_hovered {
        return "opacity-100";
    }
    "opacity-0"
}

/// A light that follows the pointer over the element around it, which it
/// makes positioned and clips. Under reduced motion it stays right under
/// the pointer, without the spring.
#[component]
pub fn Spotlight(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The side of the light, in pixels.
    #[prop(default = 200.0)]
    size: f64,
    /// The spring the light follows the pointer on.
    #[prop(default = FOLLOW_SPRING)]
    spring_options: SpringOptions,
) -> impl IntoView {
    let light = NodeRef::<Div>::new();
    let is_hovered = RwSignal::new(false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let half = size / 2.0;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(light) = light.get() else {
            return;
        };
        let Some(parent) = light.parent_element() else {
            return;
        };
        let parent: HtmlElement = parent.unchecked_into();
        let parent_style = HtmlElement::style(&parent);
        let _ = parent_style.set_property("position", "relative");
        let _ = parent_style.set_property("overflow", "hidden");
        let followed = parent.clone();
        let follow = move |event: MouseEvent| {
            let rect = followed.get_bounding_client_rect();
            let pointer_x = f64::from(event.client_x()) - rect.left();
            let pointer_y = f64::from(event.client_y()) - rect.top();
            if prefers_reduced_motion.get_untracked() {
                x.jump(pointer_x);
                y.jump(pointer_y);
                return;
            }
            x.aim(pointer_x);
            y.aim(pointer_y);
        };
        listen(&parent, "mousemove", follow);
        listen(&parent, "mouseenter", move |_: MouseEvent| {
            is_hovered.set(true)
        });
        listen(&parent, "mouseleave", move |_: MouseEvent| {
            is_hovered.set(false)
        });
    });
    let light_class = move || {
        let visibility = visibility_of(is_hovered.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[LIGHT_CLASS, LIGHT_COLORS, visibility, &caller_class])
    };
    let light_style = move || {
        let left = x.get() - half;
        let top = y.get() - half;
        format!("width:{size}px;height:{size}px;left:{left}px;top:{top}px")
    };

    view! { <div node_ref=light class=light_class style=light_style></div> }
}
