//! Icons drawn from the free set of Hugeicons, under the names ndekoui uses:
//! `CheckIcon` draws Hugeicons' `Tick02Icon`, as it does in ndekoui.
//!
//! ```ignore
//! use ndekoui_leptos::icons::CheckIcon;
//!
//! view! { <CheckIcon class="size-4" /> }
//! ```

// typed_builder puts each setter body in a block of its own.
#![allow(unused_braces)]

mod generated;

use leptos::prelude::*;

pub use generated::*;

const DEFAULT_STROKE_WIDTH: f64 = 1.75;
const DEFAULT_SIZE: f64 = 24.0;
const DEFAULT_FILL: &str = "none";

/// The props every icon takes. Other attributes reach the `<svg>` through
/// `attr:`, such as `attr:style="color: red"`.
#[derive(leptos::typed_builder_macro::TypedBuilder)]
#[builder(crate_module_path = leptos::typed_builder)]
pub struct IconProps {
    /// Classes for the `<svg>`, such as `size-4`.
    #[builder(
        default,
        setter(fn transform<M>(value: impl IntoReactiveValue<MaybeProp<String>, M>) -> MaybeProp<String> {
            value.into_reactive_value()
        })
    )]
    pub class: MaybeProp<String>,

    /// The width of every stroke, 1.75 when unset.
    #[builder(
        default = Signal::stored(DEFAULT_STROKE_WIDTH),
        setter(fn transform<M>(value: impl IntoReactiveValue<Signal<f64>, M>) -> Signal<f64> {
            value.into_reactive_value()
        })
    )]
    pub stroke_width: Signal<f64>,

    /// The width and height in pixels, 24 when unset.
    #[builder(
        default = Signal::stored(DEFAULT_SIZE),
        setter(fn transform<M>(value: impl IntoReactiveValue<Signal<f64>, M>) -> Signal<f64> {
            value.into_reactive_value()
        })
    )]
    pub size: Signal<f64>,

    /// The fill of the `<svg>`, `none` when unset.
    #[builder(
        default,
        setter(fn transform<M>(value: impl IntoReactiveValue<MaybeProp<String>, M>) -> MaybeProp<String> {
            value.into_reactive_value()
        })
    )]
    pub fill: MaybeProp<String>,
}

impl leptos::component::Props for IconProps {
    type Builder = IconPropsBuilder;

    fn builder() -> Self::Builder {
        IconProps::builder()
    }
}

/// An icon component, to keep icons in lists.
pub type Icon = fn(IconProps) -> AnyView;

fn fill_text(fill: Option<String>) -> String {
    fill.unwrap_or_else(|| DEFAULT_FILL.to_string())
}

/// Draws the `<svg>` around a glyph, with the attributes Hugeicons' React
/// component writes, in the same order.
fn draw<V: IntoView + 'static>(props: IconProps, glyph: fn(Signal<String>) -> V) -> AnyView {
    let IconProps {
        class,
        stroke_width,
        size,
        fill,
    } = props;
    let width = Signal::derive(move || stroke_width.get().to_string());
    let side = Signal::derive(move || size.get().to_string());
    let fill = move || fill_text(fill.get());
    let class = move || class.get().unwrap_or_default();
    let children = glyph(width);

    let svg = view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width=side
            height=side
            viewBox="0 0 24 24"
            fill=fill
            color="currentColor"
            class=class
            stroke-width=width
            stroke="currentColor"
            aria-hidden="true"
        >
            {children}
        </svg>
    };
    svg.into_any()
}
