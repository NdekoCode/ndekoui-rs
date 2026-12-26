use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const WASH: &str = "grain-wash pointer-events-none absolute -z-10 rounded-[inherit]";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WashShape {
    #[default]
    Top,
    Cover,
    Bar,
}

impl WashShape {
    fn class(self) -> &'static str {
        match self {
            Self::Top => "inset-x-0 top-0 h-44 max-h-full",
            Self::Cover => "inset-0",
            Self::Bar => "inset-0 [--wash-a:0%_50%] [--wash-b:24%_100%] [--wash-fade:to_right]",
        }
    }
}

fn style_of(color: Option<String>) -> Option<String> {
    let color = color?;
    let style = format!("--wash:{color}");
    Some(style)
}

fn hidden_of(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("")
}

#[component]
pub fn Wash(
    #[props(into)] color: Option<String>,
    #[props(default)] shape: WashShape,
    #[props(default = true)] is_shown: bool,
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
