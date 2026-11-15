use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::toggle::Toggle as TogglePrimitive;

const TOGGLE_BASE: &str = concat!(
    "inline-flex shrink-0 cursor-pointer select-none items-center justify-center gap-2 whitespace-nowrap rounded-md text-[13px] font-medium text-muted-foreground outline-none ",
    "transition-[color,background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) hover:bg-foreground/5 hover:text-foreground ",
    "active:not-aria-[haspopup]:scale-[0.97] ",
    "data-pressed:bg-foreground/[0.07] data-pressed:text-foreground ",
    "focus-visible:ring-[3px] focus-visible:ring-ring/25 data-disabled:pointer-events-none data-disabled:opacity-50 ",
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
);

const OUTLINE: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 data-pressed:bg-foreground/[0.05] dark:bg-foreground/[0.04] dark:data-pressed:bg-foreground/[0.09] dark:ring-foreground/15";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Outline => OUTLINE,
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ToggleSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-7 min-w-7 px-2",
            Self::Default => "h-8 min-w-8 px-2.5",
            Self::Lg => "h-9 min-w-9 px-3",
        }
    }
}

/// The classes of a toggle, joined as `cva` joins them: an empty variant
/// adds nothing.
pub fn toggle_variants(variant: ToggleVariant, size: ToggleSize) -> String {
    let parts = [TOGGLE_BASE, variant.class(), size.class()];
    let filled: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    filled.join(" ")
}

/// A button that stays pressed or released: a pin, a favourite, a filter.
#[component]
pub fn Toggle(
    #[props(default)] variant: ToggleVariant,
    #[props(default)] size: ToggleSize,
    #[props(into)] class: Option<String>,
    pressed: Option<bool>,
    #[props(default)] default_pressed: bool,
    on_pressed_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant_classes = toggle_variants(variant, size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);

    rsx! {
        TogglePrimitive {
            class: classes,
            pressed,
            default_pressed,
            on_pressed_change,
            disabled,
            onclick,
            onmousedown,
            onpointerdown,
            onkeydown,
            onkeyup,
            onfocus,
            onblur,
            onmounted,
            attributes,
            "data-slot": "toggle",
            {children}
        }
    }
}
