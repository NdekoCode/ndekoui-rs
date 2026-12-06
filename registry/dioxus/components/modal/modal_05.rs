use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GlobeIcon, LayersIcon, LinkIcon, LockIcon, UsersIcon};
use ndekoui_dioxus::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, morph_of};
use super::parts::people::{PEOPLE, Person, WORKSPACE_NAME};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::role_select::{ACCESS_LEVELS, RoleOption, RoleSelect};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum GeneralAccess {
    Invited,
    Workspace,
    Link,
}

impl GeneralAccess {
    fn value(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Workspace => "workspace",
            Self::Link => "link",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccessGlyph {
    Lock,
    Users,
    Globe,
}

#[derive(Clone, Debug, PartialEq)]
struct AccessOption {
    value: GeneralAccess,
    label: String,
    line: String,
    glyph: AccessGlyph,
}

const PROJECT_NAME: &str = "Atlas redesign";

const PROJECT_LINK: &str = "lattice.example/p/atlas-redesign";

const WORKSPACE_SIZE: usize = 42;

const INVITED_COUNT: usize = 6;

const SHOWN_AVATARS: usize = 4;

const GLYPH: &str = "size-4";

fn invited_people() -> &'static [Person] {
    &PEOPLE[..INVITED_COUNT]
}

fn access_options() -> Vec<AccessOption> {
    let invited_count = invited_people().len();
    vec![
        AccessOption {
            value: GeneralAccess::Invited,
            label: "Only people invited".to_string(),
            line: format!("{invited_count} people can open it"),
            glyph: AccessGlyph::Lock,
        },
        AccessOption {
            value: GeneralAccess::Workspace,
            label: format!("Everyone in {WORKSPACE_NAME}"),
            line: format!("{WORKSPACE_SIZE} people in the workspace can open it"),
            glyph: AccessGlyph::Users,
        },
        AccessOption {
            value: GeneralAccess::Link,
            label: "Anyone with the link".to_string(),
            line: "Opens without signing in, so share it with care".to_string(),
            glyph: AccessGlyph::Globe,
        },
    ]
}

fn general_access_of(value: &str) -> Option<GeneralAccess> {
    match value {
        "invited" => Some(GeneralAccess::Invited),
        "workspace" => Some(GeneralAccess::Workspace),
        "link" => Some(GeneralAccess::Link),
        _ => None,
    }
}

fn audience_of(access: GeneralAccess) -> String {
    match access {
        GeneralAccess::Workspace => format!("Everyone in {WORKSPACE_NAME}"),
        GeneralAccess::Link => "Anyone with the link".to_string(),
        GeneralAccess::Invited => "Only people invited".to_string(),
    }
}

fn link_levels() -> Vec<RoleOption> {
    let levels = ACCESS_LEVELS.iter().filter(|level| level.value != "manage");
    levels.copied().collect()
}

fn invited_summary() -> String {
    let invited = invited_people();
    let first = invited[0];
    let second = invited[1];
    let others_count = invited.len() - 2;
    format!(
        "{}, {} and {others_count} others were invited",
        first.name, second.name
    )
}

const ROW: &str = "relative flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5";

const TINT: &str = "bg-primary/[0.07] absolute inset-0 rounded-lg";

const KEYCAP: &str = "keycap-3d text-muted-foreground relative flex size-8 shrink-0 items-center justify-center rounded-lg";

const AVATAR_RING: &str = "ring-popover rounded-full ring-2";

const OVERFLOW_CHIP: &str = "keycap-3d text-muted-foreground ring-popover relative flex size-6 items-center justify-center rounded-full text-[10px] font-medium tabular-nums ring-2";

const ACCESS_GROUP: &str =
    "bg-card hairline-ring ring-border gap-0 rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn glyph_of(glyph: AccessGlyph) -> Element {
    match glyph {
        AccessGlyph::Lock => rsx! {
            LockIcon { class: GLYPH }
        },
        AccessGlyph::Users => rsx! {
            UsersIcon { class: GLYPH }
        },
        AccessGlyph::Globe => rsx! {
            GlobeIcon { class: GLYPH }
        },
    }
}

/// The tint behind the picked choice; it travels to the next one picked.
#[component]
fn AccessTint(travel: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = morph_of(should_reduce_motion());
    let tint = use_travel(travel, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: TINT,
            "data-ndekoui-travel": tint.mark(),
            onmounted: move |event| tint.on_mounted(event),
        }
    }
}

#[component]
fn AccessRow(option: AccessOption, is_picked: bool, travel: TravelGroup) -> Element {
    rsx! {
        label { class: ROW,
            if is_picked {
                AccessTint { travel }
            }
            span { class: KEYCAP, {glyph_of(option.glyph)} }
            span { class: "relative flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "text-[13px] font-medium", "{option.label}" }
                span { class: "text-muted-foreground text-xs", "{option.line}" }
            }
            RadioGroupItem { value: option.value.value(), class: "relative" }
        }
    }
}

#[component]
fn PeopleWithAccess() -> Element {
    let invited = invited_people();
    let shown = &invited[..SHOWN_AVATARS];
    let hidden_count = invited.len() - SHOWN_AVATARS;
    let has_hidden = hidden_count > 0;
    let summary = invited_summary();
    rsx! {
        div { class: "flex items-center gap-3",
            div { class: "flex -space-x-2",
                for person in shown.iter() {
                    PersonAvatar {
                        key: "{person.id}",
                        person: *person,
                        size: AvatarSize::Sm,
                        class: AVATAR_RING,
                    }
                }
                if has_hidden {
                    span { class: OVERFLOW_CHIP, "+{hidden_count}" }
                }
            }
            p { class: "text-muted-foreground min-w-0 text-xs", "{summary}" }
        }
    }
}

#[component]
fn ShareProject() -> Element {
    let mut access = use_signal(|| GeneralAccess::Invited);
    let mut link_level = use_signal(|| "view");
    let travel = use_travel_group();
    let group_label_id = use_id();
    let current_access = access();
    let is_open_beyond_invites = current_access != GeneralAccess::Invited;
    let audience = audience_of(current_access);
    let audience_line = format!("{audience} can");
    let change_access = move |value: String| {
        let next = general_access_of(&value);
        if let Some(next) = next {
            access.set(next);
        }
    };
    let change_link_level = move |level: &'static str| link_level.set(level);
    let title = format!("Share {PROJECT_NAME}");
    let link_text = format!("https://{PROJECT_LINK}");
    rsx! {
        div { class: "flex flex-col gap-3",
            span { class: "gem-plate flex size-10 items-center justify-center rounded-xl [--gem:var(--info)]",
                LayersIcon { class: "size-5", stroke_width: 2.25 }
            }
            ModalHeader {
                ModalTitle { "{title}" }
                ModalDescription { "Pick who can open the project, then send them the link" }
            }
        }
        div { class: "flex flex-col gap-2",
            p { id: "{group_label_id}", class: "text-[13px] font-medium", "Who can open it" }
            RadioGroup {
                aria_labelledby: "{group_label_id}",
                value: current_access.value(),
                on_value_change: change_access,
                class: ACCESS_GROUP,
                for option in access_options() {
                    AccessRow {
                        key: "{option.value.value()}",
                        is_picked: option.value == current_access,
                        travel,
                        option: option.clone(),
                    }
                }
            }
            AnimatedSize {
                if is_open_beyond_invites {
                    div { class: "flex items-center justify-between gap-3 pt-1 pl-3",
                        Swap {
                            swap_key: audience,
                            kind: SwapKind::Label,
                            class: "text-muted-foreground flex min-w-0 text-xs",
                            "{audience_line}"
                        }
                        RoleSelect {
                            label: "What people who open the link can do",
                            value: link_level(),
                            options: link_levels(),
                            on_value_change: change_link_level,
                        }
                    }
                }
            }
        }
        div { class: "bg-foreground/[0.03] flex items-center gap-3 rounded-xl p-2 pl-3",
            LinkIcon { class: "text-muted-foreground size-4 shrink-0" }
            p { class: "text-muted-foreground min-w-0 flex-1 truncate text-[13px]",
                "{PROJECT_LINK}"
            }
            CopyButton {
                text: link_text,
                label: "Copy link",
                announcement: "Project link copied",
            }
        }
        PeopleWithAccess {}
        ModalFooter {
            ModalCloseButton { "Done" }
        }
    }
}

fn share_project(_: ()) -> Element {
    rsx! {
        ShareProject {}
    }
}

/// Sharing a project: who can open it, with a tint that travels to the
/// picked choice, what the link allows, and the link to copy.
#[component]
pub fn Modal05() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the share dialog",
            size: ModalSize::Md,
            content: share_project,
        }
    }
}
