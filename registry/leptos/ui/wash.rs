use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    #[prop(into, optional)] color: MaybeProp<String>,
    #[prop(into, optional)] shape: Signal<WashShape>,
    #[prop(into, default = true.into())] is_shown: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let shape_class = shape.get().class();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[WASH, shape_class, &caller_classes])
    };
    let hidden = move || {
        let shown = is_shown.get();
        hidden_of(shown)
    };
    let style = move || {
        let hue = color.get();
        style_of(hue)
    };

    view! { <span aria-hidden="true" data-hidden=hidden style=style class=classes /> }
}
