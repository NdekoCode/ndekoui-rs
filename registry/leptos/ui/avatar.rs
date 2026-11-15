#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::avatar::{
    AvatarFallback as AvatarFallbackPrimitive, AvatarImage as AvatarImagePrimitive,
    AvatarRoot as AvatarPrimitive, ImageLoadingStatus,
};
use ndekoui_leptos::cn;

use crate::components::lib::mesh::mesh_of;

const AVATAR: &str = "text-muted-foreground hairline-ring ring-foreground/10 relative inline-flex size-8 shrink-0 items-center justify-center overflow-hidden rounded-full align-middle text-xs font-medium select-none";

const AVATAR_IMAGE: &str =
    "size-full object-cover transition-opacity duration-200 data-starting-style:opacity-0";

const AVATAR_FALLBACK: &str = "bg-muted flex size-full items-center justify-center";

/// The fill of an avatar: the gradient drawn from its seed, or the muted
/// surface without one.
fn fill_of(seed: Option<&str>) -> &'static str {
    if seed.is_none() {
        return "bg-muted";
    }
    "mesh-fill"
}

/// The gradient's properties, then the caller's own style, which can still
/// override any of them.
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

/// A round picture of someone: the image once it has loaded, its fallback
/// until then. Someone without a picture gets a gradient drawn from `seed`,
/// the same every time. Its other attributes, such as `role` and
/// `aria-label`, reach the `<span>` through `attr:`.
#[component]
pub fn Avatar(
    /// A name or an address. Someone without a picture gets a gradient drawn
    /// from it, the same every time.
    #[prop(into, optional)]
    seed: MaybeProp<String>,
    /// Your own inline style, written after the gradient's properties, so it
    /// can override any of them.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let chosen_seed = seed.get();
        let fill = fill_of(chosen_seed.as_deref());
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[AVATAR, fill, &caller_classes])
    });
    let root_style = move || {
        let chosen_seed = seed.get();
        let caller_style = style.get();
        style_with_mesh(chosen_seed.as_deref(), caller_style)
    };

    // The children run inside the root, which hands them its context.
    view! {
        <AvatarPrimitive class=classes attr:data-slot="avatar" attr:style=root_style>
            {children.map(|children| children())}
        </AvatarPrimitive>
    }
}

/// The picture of an avatar, which fades in once it has loaded. Its other
/// attributes, such as `alt`, reach the `<img>` through `attr:`.
#[component]
pub fn AvatarImage(
    #[prop(into, optional)] src: MaybeProp<String>,
    #[prop(into, optional)] src_set: MaybeProp<String>,
    #[prop(into, optional)] sizes: MaybeProp<String>,
    #[prop(into, optional)] cross_origin: MaybeProp<String>,
    #[prop(into, optional)] referrer_policy: MaybeProp<String>,
    #[prop(into, optional)] on_loading_status_change: Option<Callback<ImageLoadingStatus>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[AVATAR_IMAGE, &caller_classes])
    });

    view! {
        <AvatarImagePrimitive
            src=src
            src_set=src_set
            sizes=sizes
            cross_origin=cross_origin
            referrer_policy=referrer_policy
            nostrip:on_loading_status_change=on_loading_status_change
            class=classes
            attr:data-slot="avatar-image"
        />
    }
}

/// What an avatar shows until its picture has loaded, such as initials,
/// once `delay` milliseconds have passed. Its other attributes reach the
/// `<span>` through `attr:`.
#[component]
pub fn AvatarFallback(
    #[prop(into, optional)] delay: Signal<u32>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[AVATAR_FALLBACK, &caller_classes])
    });

    view! {
        <AvatarFallbackPrimitive delay=delay class=classes attr:data-slot="avatar-fallback">
            {
                let content = children.clone();
                content.map(|children| children())
            }
        </AvatarFallbackPrimitive>
    }
}
