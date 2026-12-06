use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{Transition, size_style, use_measured_size};
use ndekoui_leptos::use_prefers_reduced_motion;

pub use ndekoui_leptos::motion::SizeAxis;

const SIZE_SPRING: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

/// The element `AnimatedSize` draws, as its `as` prop.
#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedSizeAs {
    #[default]
    Div,
    Span,
}

fn transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    SIZE_SPRING
}

fn outer_class_of(caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    cn(&["-m-1 overflow-hidden", &caller_classes])
}

fn width_class_of(is_width_animated: bool) -> &'static str {
    if is_width_animated {
        return "w-max";
    }
    ""
}

fn inner_class_of(is_width_animated: bool, caller_class: Option<String>) -> String {
    let width_class = width_class_of(is_width_animated);
    let caller_classes = caller_class.unwrap_or_default();
    cn(&["p-1", width_class, &caller_classes])
}

fn span_class_of(outer_class: &str) -> String {
    cn(&["inline-block align-middle", outer_class])
}

fn span_content_class_of(inner_class: &str) -> String {
    cn(&["block", inner_class])
}

/// Animates its own size to the size of its content, so a container that
/// changes content resizes smoothly. Attributes added with `attr:` land on
/// the container; `aria_hidden` and `role` land on the measured content, as React
/// spreads its other props there.
#[component]
pub fn AnimatedSize(
    #[prop(into, optional)] axis: Signal<SizeAxis>,
    /// `Span` keeps the markup valid inside a button or a label.
    #[prop(optional)]
    r#as: AnimatedSizeAs,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes of the measured content, for example its flex layout.
    #[prop(into, optional)]
    content_class: MaybeProp<String>,
    /// `aria-hidden` of the measured content.
    #[prop(into, optional)]
    aria_hidden: MaybeProp<String>,
    /// `role` of the measured content.
    #[prop(into, optional)]
    role: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let content = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let style = move || {
        let transition = transition_of(should_reduce_motion.get());
        let size = content.size();
        size_style(axis.get(), size, &transition)
    };
    let outer_class = Signal::derive(move || {
        let caller_class = class.get();
        outer_class_of(caller_class)
    });
    let inner_class = Signal::derive(move || {
        let current_axis = axis.get();
        let is_width_animated = current_axis.moves_width();
        let caller_class = content_class.get();
        inner_class_of(is_width_animated, caller_class)
    });

    match r#as {
        AnimatedSizeAs::Span => {
            let span_class = move || span_class_of(&outer_class.get());
            let span_content_class = move || span_content_class_of(&inner_class.get());
            view! {
                <span data-slot="animated-size" class=span_class style=style>
                    <span
                        node_ref=content.node()
                        class=span_content_class
                        aria-hidden=aria_hidden
                        role=role
                    >
                        {children()}
                    </span>
                </span>
            }
            .into_any()
        }
        AnimatedSizeAs::Div => view! {
            <div data-slot="animated-size" class=outer_class style=style>
                <div node_ref=content.node() class=inner_class aria-hidden=aria_hidden role=role>
                    {children()}
                </div>
            </div>
        }
        .into_any(),
    }
}
