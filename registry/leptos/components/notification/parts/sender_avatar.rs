use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    AtSignIcon, CircleDashedIcon, MailIcon, MessageCircleIcon, UserRoundPlusIcon,
};

use crate::components::ui::avatar::Avatar;

use super::people::Person;

const GLYPH_STROKE: f64 = 2.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Comment,
    Assigned,
    Status,
    Invite,
}

/// How a kind of notification shows: its name, its colour and its glyph,
/// drawn with the classes it is given.
#[derive(Clone, Copy)]
pub struct KindMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub glyph: fn(&'static str) -> AnyView,
}

fn mention_glyph(class: &'static str) -> AnyView {
    view! { <AtSignIcon stroke_width=GLYPH_STROKE class=class /> }.into_any()
}

fn comment_glyph(class: &'static str) -> AnyView {
    view! { <MessageCircleIcon stroke_width=GLYPH_STROKE class=class /> }.into_any()
}

fn assigned_glyph(class: &'static str) -> AnyView {
    view! { <UserRoundPlusIcon stroke_width=GLYPH_STROKE class=class /> }.into_any()
}

fn status_glyph(class: &'static str) -> AnyView {
    view! { <CircleDashedIcon stroke_width=GLYPH_STROKE class=class /> }.into_any()
}

fn invite_glyph(class: &'static str) -> AnyView {
    view! { <MailIcon stroke_width=GLYPH_STROKE class=class /> }.into_any()
}

pub fn kind_meta_of(kind: NotificationKind) -> KindMeta {
    match kind {
        NotificationKind::Mention => KindMeta {
            label: "Mention",
            color: "var(--info)",
            glyph: mention_glyph,
        },
        NotificationKind::Comment => KindMeta {
            label: "Comment",
            color: "var(--success)",
            glyph: comment_glyph,
        },
        NotificationKind::Assigned => KindMeta {
            label: "Assignment",
            color: "var(--primary)",
            glyph: assigned_glyph,
        },
        NotificationKind::Status => KindMeta {
            label: "Status change",
            color: "var(--muted-foreground)",
            glyph: status_glyph,
        },
        NotificationKind::Invite => KindMeta {
            label: "Invitation",
            color: "var(--warning)",
            glyph: invite_glyph,
        },
    }
}

/// A sender's face with the kind of the notification on its lower corner.
#[component]
pub fn SenderAvatar(
    person: Person,
    kind: NotificationKind,
    /// The colour behind the badge's cut-out: the surface the avatar sits on.
    #[prop(into, default = "bg-card".into())]
    surface_class: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let meta = kind_meta_of(kind);
    let badge_style = format!("--chip:{}", meta.color);
    let surface_classes = cn(&[
        "absolute -end-1 -bottom-1 inline-flex rounded-full p-px",
        &surface_class,
    ]);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["relative inline-flex shrink-0", &caller_classes])
    };
    view! {
        <span class=classes>
            <Avatar class="size-8" seed=person.name />
            <span aria-hidden="true" class=surface_classes>
                <span
                    style=badge_style
                    class="chip-3d inline-flex size-4 items-center justify-center rounded-full"
                >
                    {(meta.glyph)("size-2.5")}
                </span>
            </span>
        </span>
    }
}
