use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{SpringOptions, scale_transform, use_scroll, use_spring};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_STIFFNESS: f64 = 200.0;

const DEFAULT_DAMPING: f64 = 50.0;

const DEFAULT_REST_DELTA: f64 = 0.001;

const ROOT_CLASS: &str = "inset-x-0 top-0 h-1 origin-left";

/// The caller's spring over the default one, field by field.
fn spring_of(options: SpringOptions) -> SpringOptions {
    SpringOptions {
        stiffness: options.stiffness.or(Some(DEFAULT_STIFFNESS)),
        damping: options.damping.or(Some(DEFAULT_DAMPING)),
        rest_delta: options.rest_delta.or(Some(DEFAULT_REST_DELTA)),
        ..options
    }
}

/// A bar that fills as the page, or a scrolling area, is read. A spring
/// smooths it; under reduced motion it follows the scroll as it is.
#[component]
pub fn ScrollProgress(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The spring of the bar. What it leaves out keeps the default: a
    /// stiffness of 200 and a damping of 50.
    #[prop(default = SpringOptions::NONE)]
    spring_options: SpringOptions,
    /// The area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let progress = use_scroll(container_ref).y_progress();
    let smooth_progress = use_spring(progress, spring_of(spring_options));
    let scale = move || {
        if should_reduce_motion.get() {
            return progress.get();
        }
        smooth_progress.get()
    };
    let style = move || {
        let transform = scale_transform("scaleX", scale());
        format!("transform:{transform}")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };

    view! { <div class=root_class style=style></div> }
}
