use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use ndekoui_leptos::motion::{SpringOptions, use_spring_follow};
use ndekoui_leptos::use_prefers_reduced_motion;

/// How far the pointer goes from the centre, as a share of the side.
const HALF: f64 = 0.5;

/// Where a value lies between `from` and `to` when the pointer is at
/// `position`, from -0.5 to 0.5.
fn along(position: f64, from: f64, to: f64) -> f64 {
    let clamped = position.clamp(-HALF, HALF);
    let progress = clamped + HALF;
    let span = to - from;
    from + span * progress
}

fn transform_of(x: f64, y: f64, factor: f64) -> String {
    let rotate_x = along(y, -factor, factor);
    let rotate_y = along(x, factor, -factor);
    format!("perspective(1000px) rotateX({rotate_x}deg) rotateY({rotate_y}deg)")
}

/// The turn at the top left corner: a reversed card turns the other way.
fn signed_factor_of(rotation_factor: f64, is_revese: bool) -> f64 {
    if is_revese {
        return -rotation_factor;
    }
    rotation_factor
}

fn lead_style_of(style: Option<String>) -> String {
    let Some(style) = style else {
        return "transform-style:preserve-3d".to_string();
    };
    format!("transform-style:preserve-3d;{style}")
}

/// A card that leans under the pointer, on a spring, and settles back when
/// the pointer leaves. Under reduced motion it stays flat.
#[component]
pub fn Tilt(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// More inline styles, written before the turn.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    /// How far the card leans at its edges, in degrees.
    #[prop(default = 15.0)]
    rotation_factor: f64,
    /// Leans the card away from the pointer instead of towards it.
    #[prop(optional)]
    is_revese: bool,
    /// The spring the card leans on.
    #[prop(default = SpringOptions::NONE)]
    spring_options: SpringOptions,
) -> impl IntoView {
    let card = NodeRef::<Div>::new();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let factor = signed_factor_of(rotation_factor, is_revese);
    let lean = move |event: MouseEvent| {
        let Some(card) = card.get_untracked() else {
            return;
        };
        if prefers_reduced_motion.get_untracked() {
            return;
        }
        let rect = card.get_bounding_client_rect();
        let mouse_x = f64::from(event.client_x()) - rect.left();
        let mouse_y = f64::from(event.client_y()) - rect.top();
        x.aim(mouse_x / rect.width() - HALF);
        y.aim(mouse_y / rect.height() - HALF);
    };
    let settle = move |_: MouseEvent| {
        x.aim(0.0);
        y.aim(0.0);
    };
    let card_class = move || class.get();
    let card_style = move || {
        let lead = lead_style_of(style.get());
        let transform = transform_of(x.get(), y.get(), factor);
        format!("{lead};transform:{transform}")
    };

    view! {
        <div
            node_ref=card
            class=card_class
            style=card_style
            on:mousemove=lean
            on:mouseleave=settle
        >
            {children()}
        </div>
    }
}
