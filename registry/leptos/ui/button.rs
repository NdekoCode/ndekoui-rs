use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::button::Button as ButtonPrimitive;
use ndekoui_leptos::cn;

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
fn role_of(role: Option<String>, href: Option<String>) -> Option<String> {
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
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] focusable_when_disabled: Signal<bool>,
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] role: MaybeProp<String>,
    #[prop(into, optional)] tabindex: MaybeProp<i32>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_mouse_down: Option<Callback<ev::MouseEvent>>,
    #[prop(into, optional)] on_pointer_down: Option<Callback<ev::PointerEvent>>,
    #[prop(into, optional)] on_key_down: Option<Callback<ev::KeyboardEvent>>,
    #[prop(into, optional)] on_key_up: Option<Callback<ev::KeyboardEvent>>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let variant_classes = button_variants(variant.get(), size.get());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[&variant_classes, &caller_classes])
    });
    let chosen_role = Signal::derive(move || {
        let caller_role = role.get();
        let link_href = href.get();
        role_of(caller_role, link_href)
    });

    view! {
        <ButtonPrimitive
            class=classes
            disabled=disabled
            focusable_when_disabled=focusable_when_disabled
            href=href
            r#type=r#type
            role=chosen_role
            tabindex=tabindex
            nostrip:on_click=on_click
            nostrip:on_mouse_down=on_mouse_down
            nostrip:on_pointer_down=on_pointer_down
            nostrip:on_key_down=on_key_down
            nostrip:on_key_up=on_key_up
            attr:data-slot="button"
        >
            {children()}
        </ButtonPrimitive>
    }
}
