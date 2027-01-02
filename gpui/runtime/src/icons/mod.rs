//! Every icon of the Dioxus edition, under the same name.
//!
//! `PlusIcon::new()` draws one. `PlusIcon` alone is a value of type [`Icon`],
//! to keep in a list and draw later with [`Icon::draw`].

use gpui::prelude::*;
use gpui::{App, Pixels, RenderOnce, Role, SharedString, Window, div, px};

use crate::component;
use crate::component::Key;
use crate::look::{Body, Look, Looked, Vars, cn, env, icon_default, icon_look};

mod generated;
mod ink;
mod native;

pub use generated::*;
pub use ink::{Ink, ink};
pub use native::*;

const DEFAULT_STROKE_WIDTH: f32 = 1.75;
const DEFAULT_SIZE: f32 = 24.0;
const NO_FILL: &str = "none";
const FULL_FILL: &str = "currentColor";

macro_rules! icons {
    ($($name:ident = $shapes:literal;)*) => {
        $(
            pub enum $name {}

            impl $name {
                #[track_caller]
                #[allow(clippy::new_ret_no_self, reason = "every icon is the same element")]
                pub fn new() -> $crate::icons::IconView {
                    $name.draw()
                }
            }

            #[allow(non_upper_case_globals, reason = "it is named after its type")]
            pub const $name: $crate::icons::Icon = $crate::icons::Icon::from_shapes($shapes);
        )*
    };
}

use icons;

/// One of the icons, not drawn yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon {
    shapes: &'static str,
}

impl Icon {
    /// Takes the shapes of a 24 by 24 drawing, as SVG text. They get the stroke of
    /// the icon, and no fill unless they ask for one.
    pub const fn from_shapes(shapes: &'static str) -> Self {
        Self { shapes }
    }

    #[track_caller]
    pub fn draw(self) -> IconView {
        IconView {
            key: Key::here(),
            icon: self,
            stroke_width: DEFAULT_STROKE_WIDTH,
            size: None,
            is_filled: false,
            label: None,
            look: Look::new(),
        }
    }
}

/// An icon on the page.
pub struct IconView {
    key: Key,
    icon: Icon,
    stroke_width: f32,
    size: Option<Pixels>,
    is_filled: bool,
    label: Option<SharedString>,
    look: Look,
}

component!(IconView);

impl IconView {
    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// The width of the lines, on a drawing 24 wide.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Fills the shapes with the colour of the lines.
    pub fn filled(mut self) -> Self {
        self.is_filled = true;
        self
    }

    /// What a screen reader says. Without it the icon is left out.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn svg(&self, look: &Look, window: &Window) -> String {
        let is_filled = self.is_filled || asks_fill(look, window);
        let mut fill = NO_FILL;
        if is_filled {
            fill = FULL_FILL;
        }
        let width = look.extra.stroke_width.unwrap_or(self.stroke_width);
        let shapes = self.icon.shapes;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{fill}" stroke="currentColor" stroke-width="{width}">{shapes}</svg>"#
        )
    }
}

/// `fill-current` reads the text colour, so it stands in a rule and not in the look itself.
fn asks_fill(look: &Look, window: &Window) -> bool {
    if let Some(fill) = look.extra.fill {
        return fill.is_some();
    }
    let frame = env::frame();
    let vars = Vars::new(&look.vars, frame.as_deref(), window);
    let mut rules = look.rules.iter();
    rules.any(|rule| match &rule.body {
        Body::Late(build) => build(Look::new(), &vars).extra.fill.flatten().is_some(),
        Body::Look(_) => false,
    })
}

impl RenderOnce for IconView {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let resting = Look::new().flex_shrink_0().size(px(DEFAULT_SIZE));
        let mut own = Look::new();
        if let Some(size) = self.size {
            own = own.size(size);
        }
        let look = cn([resting, icon_default(), own, self.look.clone(), icon_look()]);
        let drawing = ink::square_ink(self.svg(&look, window));
        div()
            .id("icon")
            .look(look)
            .when_some(self.label, |icon, label| {
                icon.role(Role::Image).aria_label(label)
            })
            .child(drawing)
    }
}
