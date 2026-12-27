#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::dioxus_core::AttributeValue;
use dioxus::prelude::*;
use ndekoui_dioxus::avatar::{
    AvatarFallback as AvatarFallbackPrimitive, AvatarImage as AvatarImagePrimitive,
    AvatarRoot as AvatarPrimitive, ImageLoadingStatus,
};
use ndekoui_dioxus::cn;

use crate::components::lib::mesh::mesh_of;

const AVATAR: &str = "text-muted-foreground hairline-ring ring-foreground/10 relative inline-flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-full align-middle text-xs font-medium select-none";

const AVATAR_IMAGE: &str =
    "size-full object-cover transition-opacity duration-200 data-starting-style:opacity-0";

const AVATAR_FALLBACK: &str = "bg-muted flex size-full items-center justify-center";

const STYLE: &str = "style";

fn fill_of(seed: Option<&str>) -> &'static str {
    if seed.is_none() {
        return "bg-muted";
    }
    "mesh-fill"
}

fn style_with_mesh(seed: Option<&str>, style: Option<String>) -> Option<String> {
    let Some(seed) = seed else {
        return style;
    };
    let mesh = mesh_of(seed);
    let properties = mesh.css();
    let Some(style) = style else {
        return Some(properties);
    };
    let merged = format!("{properties};{style}");
    Some(merged)
}

fn is_inline_style(attribute: &Attribute) -> bool {
    let is_named_style = attribute.name == STYLE;
    let has_no_namespace = attribute.namespace.is_none();
    is_named_style && has_no_namespace
}

fn split_style(attributes: Vec<Attribute>) -> (Option<String>, Vec<Attribute>) {
    let mut style = None;
    let mut others = Vec::new();
    for attribute in attributes {
        let is_style = is_inline_style(&attribute);
        if !is_style {
            others.push(attribute);
            continue;
        }
        if let AttributeValue::Text(text) = attribute.value {
            style = Some(text);
        }
    }
    (style, others)
}

#[component]
pub fn Avatar(
    #[props(into)] seed: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let fill = fill_of(seed.as_deref());
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AVATAR, fill, &caller_classes]);
    let (caller_style, others) = split_style(attributes);
    let root_style = style_with_mesh(seed.as_deref(), caller_style);

    rsx! {
        AvatarPrimitive {
            class: classes,
            style: root_style,
            attributes: others,
            "data-slot": "avatar",
            "data-seed": seed,
            {children}
        }
    }
}

#[component]
pub fn AvatarImage(
    #[props(into)] src: Option<String>,
    #[props(into)] alt: Option<String>,
    #[props(into)] src_set: Option<String>,
    #[props(into)] sizes: Option<String>,
    #[props(into)] cross_origin: Option<String>,
    #[props(into)] referrer_policy: Option<String>,
    on_loading_status_change: Option<EventHandler<ImageLoadingStatus>>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = img)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AVATAR_IMAGE, &caller_classes]);

    rsx! {
        AvatarImagePrimitive {
            src,
            alt,
            src_set,
            sizes,
            cross_origin,
            referrer_policy,
            on_loading_status_change,
            class: classes,
            attributes,
            "data-slot": "avatar-image",
        }
    }
}

#[component]
pub fn AvatarFallback(
    #[props(default)] delay: u32,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AVATAR_FALLBACK, &caller_classes]);

    rsx! {
        AvatarFallbackPrimitive {
            delay,
            class: classes,
            attributes,
            "data-slot": "avatar-fallback",
            {children}
        }
    }
}
