use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{Transition, size_style, use_measured_size};
use ndekoui_dioxus::use_prefers_reduced_motion;

pub use ndekoui_dioxus::motion::SizeAxis;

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
/// changes content resizes smoothly. Attributes the caller adds land on the
/// content.
#[component]
pub fn AnimatedSize(
    #[props(default)] axis: SizeAxis,
    /// `Span` keeps the markup valid inside a button or a label.
    #[props(default)]
    r#as: AnimatedSizeAs,
    #[props(into)] class: Option<String>,
    /// Classes of the measured content, for example its flex layout.
    #[props(into)]
    content_class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let content = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = transition_of(should_reduce_motion());
    let size = content.size();
    let style = size_style(axis, size, &transition);
    let outer_class = outer_class_of(class);
    let is_width_animated = axis.moves_width();
    let inner_class = inner_class_of(is_width_animated, content_class);

    match r#as {
        AnimatedSizeAs::Span => {
            let span_class = span_class_of(&outer_class);
            let span_content_class = span_content_class_of(&inner_class);
            rsx! {
                span {
                    "data-slot": "animated-size",
                    class: span_class,
                    style,
                    span {
                        class: span_content_class,
                        onresize: move |event| content.measure(event),
                        ..attributes,
                        {children}
                    }
                }
            }
        }
        AnimatedSizeAs::Div => rsx! {
            div { "data-slot": "animated-size", class: outer_class, style,
                div {
                    class: inner_class,
                    onresize: move |event| content.measure(event),
                    ..attributes,
                    {children}
                }
            }
        },
    }
}
