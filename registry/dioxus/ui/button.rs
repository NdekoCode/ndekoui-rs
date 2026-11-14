use dioxus::prelude::*;
use ndekoui_dioxus::button::Button as ButtonPrimitive;
use ndekoui_dioxus::cn;

const PRIMARY: &str = concat!(
    "bg-primary text-primary-foreground hover:bg-primary/90 ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.14),inset_0_1px_0_rgb(255_255_255/0.12)] ",
    "hairline-ring ring-(--ring-color) [--ring-color:color-mix(in_oklab,black_18%,var(--primary))] ",
    "dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))]",
);

const DESTRUCTIVE: &str = concat!(
    "bg-destructive text-white hover:bg-destructive/90 ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.14),inset_0_1px_0_rgb(255_255_255/0.12)] ",
    "hairline-ring ring-(--ring-color) [--ring-color:color-mix(in_oklab,black_18%,var(--destructive))] ",
    "dark:[--ring-color:color-mix(in_oklab,white_15%,var(--destructive))]",
);

const OUTLINE: &str = concat!(
    "bg-card text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 ",
    "hover:bg-foreground/[0.03] data-popup-open:bg-foreground/[0.04] aria-expanded:bg-foreground/[0.04] ",
    "dark:bg-foreground/[0.04] dark:ring-foreground/15 dark:hover:bg-foreground/[0.07] dark:data-popup-open:bg-foreground/[0.08] dark:aria-expanded:bg-foreground/[0.08] dark:focus-visible:ring-ring",
);

const GHOST: &str = "rounded-md hover:bg-foreground/5 hover:text-foreground data-popup-open:bg-foreground/5 aria-expanded:bg-foreground/5";

const BUTTON_BASE: &str = concat!(
    "group/button relative inline-flex shrink-0 cursor-pointer select-none items-center justify-center gap-2 whitespace-nowrap rounded-full font-medium ",
    "outline-none transition-[color,background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) ",
    "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background ",
    "active:not-aria-[haspopup]:scale-[0.97] ",
    "disabled:pointer-events-none disabled:opacity-50 data-disabled:pointer-events-none data-disabled:opacity-50 ",
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
);

const LINK_ROLE: &str = "link";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

impl ButtonVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => PRIMARY,
            Self::Destructive => DESTRUCTIVE,
            Self::Outline => OUTLINE,
            Self::Secondary => "bg-foreground/[0.06] text-foreground hover:bg-foreground/[0.09]",
            Self::Ghost => GHOST,
            Self::Link => "rounded-md text-primary-ink underline-offset-4 hover:underline",
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
    IconSm,
    Icon,
    IconLg,
}

impl ButtonSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-7 px-2.5 text-xs",
            Self::Default => "h-8 px-3.5 text-[13px]",
            Self::Lg => "h-9 px-4 text-[13px]",
            Self::IconSm => "size-7",
            Self::Icon => "size-8",
            Self::IconLg => "size-9",
        }
    }
}

pub fn button_variants(variant: ButtonVariant, size: ButtonSize) -> String {
    let parts = [BUTTON_BASE, variant.class(), size.class()];
    parts.join(" ")
}

/// Base UI gives a link drawn as a button `role="button"`: it stays a link
/// for screen readers, unless the caller gives a role.
fn role_of(role: Option<String>, href: Option<&String>) -> Option<String> {
    if role.is_some() {
        return role;
    }
    if href.is_some() {
        return Some(LINK_ROLE.to_string());
    }
    None
}

/// A pill button. With `href`, it draws a link that looks like a button,
/// as `render={<a href />}` does in ndekoui.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] focusable_when_disabled: bool,
    #[props(into)] href: Option<String>,
    #[props(into)] r#type: Option<String>,
    #[props(into)] role: Option<String>,
    tabindex: Option<i32>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onpointerup: Option<EventHandler<PointerEvent>>,
    onpointerleave: Option<EventHandler<PointerEvent>>,
    onpointercancel: Option<EventHandler<PointerEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    oncontextmenu: Option<EventHandler<MouseEvent>>,
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant_classes = button_variants(variant, size);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);
    let chosen_role = role_of(role, href.as_ref());

    rsx! {
        ButtonPrimitive {
            class: classes,
            disabled,
            focusable_when_disabled,
            href,
            r#type,
            role: chosen_role,
            tabindex,
            onclick,
            onmousedown,
            onpointerdown,
            onkeydown,
            onkeyup,
            onpointerup,
            onpointerleave,
            onpointercancel,
            onfocus,
            onblur,
            oncontextmenu,
            onmounted,
            attributes,
            "data-slot": "button",
            {children}
        }
    }
}
