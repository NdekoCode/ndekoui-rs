//! `use ndekoui_gpui::prelude::*;` at the top of an item.

pub use gpui::prelude::*;
pub use gpui::{
    AnyElement, App, BoxShadow, CursorStyle, ElementId, FontWeight, Hsla, IntoElement, MouseButton,
    ObjectFit, Pixels, RenderOnce, SharedString, Window, auto, black, div, img, px, relative, rems,
    rgb, rgba, svg, transparent_black, white,
};

pub use crate::callback::{Callback, EventHandler};
pub use crate::component;
pub use crate::component::Key;
pub use crate::id::use_id;
pub use crate::look::*;
pub use crate::motion::{Carry, prefers_reduced_motion, use_prefers_reduced_motion};
pub use crate::paint::{ConicGradient, Edge, RadialGradient, mix};
pub use crate::state::*;
pub use crate::theme::{FONT, MONO, SERIF, Theme, theme};
