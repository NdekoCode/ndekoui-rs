use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

struct Member {
    value: &'static str,
    name: &'static str,
    handle: &'static str,
}

impl PartialEq for Member {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const MEMBERS: &[Member] = &[
    Member {
        value: "jenny",
        name: "Jenny Hamilton",
        handle: "@jennycodes",
    },
    Member {
        value: "paul",
        name: "Paul Smith",
        handle: "@paulsmith",
    },
    Member {
        value: "luna",
        name: "Luna Wyen",
        handle: "@wyen.luna",
    },
];

/// The label the trigger shows for a value of `MEMBERS`, or the value
/// itself when no row holds it.
fn draw_member_label(value: String) -> Element {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return rsx! { "{value}" };
    };
    rsx! {
        MemberPortrait { member }
    }
}

#[component]
fn MemberPortrait(member: &'static Member) -> Element {
    rsx! {
        span { class: "flex min-w-0 items-center gap-2.5",
            Avatar { aria_hidden: "true", seed: "{member.name}" }
            span { class: "flex min-w-0 flex-col gap-0.5",
                span { class: "truncate font-medium", "{member.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{member.handle}" }
            }
        }
    }
}

/// Two-line rows with an avatar, a name and a handle.
#[component]
pub fn Select40() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Reviewer" }
            Select { label_view: draw_member_label, default_value: "jenny",
                SelectTrigger { class: "h-auto py-1.5 ps-1.5",
                    SelectValue { placeholder: "Pick a reviewer" }
                }
                SelectContent {
                    for member in MEMBERS.iter() {
                        SelectItem {
                            key: "{member.value}",
                            value: "{member.value}",
                            label: "{member.name}",
                            class: "h-auto py-1.5",
                            MemberPortrait { member }
                        }
                    }
                }
            }
        }
    }
}
