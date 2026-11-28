use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const WASH: &str = "grain-wash pointer-events-none absolute -z-10 rounded-[inherit]";

/// The place a wash takes on its surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WashShape {
    /// Pours from the top edge of a card.
    #[default]
    Top,
    /// Fills a surface.
    Cover,
    /// Runs from the start of a bar.
    Bar,
}

impl WashShape {
    /// Where the ink sits and which way it fades.
    fn class(self) -> &'static str {
        match self {
            Self::Top => "inset-x-0 top-0 h-44 max-h-full",
            Self::Cover => "inset-0",
            Self::Bar => "inset-0 [--wash-a:0%_50%] [--wash-b:24%_100%] [--wash-fade:to_right]",
        }
    }
}

/// The inline style that sets the ink's hue, none for the primary colour.
fn style_of(color: Option<String>) -> Option<String> {
    let color = color?;
    let style = format!("--wash:{color}");
    Some(style)
}

/// The attribute is present only while the wash is hidden; the material
/// fades on it.
fn hidden_of(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("")
}

/// Ink with grain behind the content of a surface. The surface is
/// `relative isolate` and the wash is its first child: the ink stays under
/// the text and takes the corners of the surface, so nothing has to be
/// clipped. One per view: the featured surface, or what is live right now
/// in the hue of its state.
#[component]
pub fn Wash(
    /// The hue of the ink: a token or any CSS colour. The primary colour
    /// when left out.
    #[props(into)]
    color: Option<String>,
    /// Where the ink sits on the surface.
    #[props(default)]
    shape: WashShape,
    /// A wash that says "live right now" follows a state: it fades out
    /// when this is false.
    #[props(default = true)]
    is_shown: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[WASH, shape.class(), &caller_classes]);
    let hidden = hidden_of(is_shown);
    let style = style_of(color);

    rsx! {
        span {
            "aria-hidden": "true",
            "data-hidden": hidden,
            style,
            class: classes,
        }
    }
}
