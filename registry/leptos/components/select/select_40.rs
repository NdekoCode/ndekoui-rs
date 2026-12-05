use leptos::prelude::*;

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
fn draw_member_label(value: String) -> AnyView {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return value.into_any();
    };
    view! { <MemberPortrait member=member /> }.into_any()
}

fn member_of(member: &'static Member) -> impl IntoView + use<> {
    let value = member.value;
    let label = member.name;
    view! {
        <SelectItem value=value label=label class="h-auto py-1.5">
            <MemberPortrait member=member />
        </SelectItem>
    }
}

#[component]
fn MemberPortrait(member: &'static Member) -> impl IntoView {
    let seed = member.name;
    view! {
        <span class="flex min-w-0 items-center gap-2.5">
            <Avatar attr:aria-hidden="true" seed=seed />
            <span class="flex min-w-0 flex-col gap-0.5">
                <span class="truncate font-medium">{member.name}</span>
                <span class="text-muted-foreground truncate text-xs">{member.handle}</span>
            </span>
        </span>
    }
}

/// Two-line rows with an avatar, a name and a handle.
#[component]
pub fn Select40() -> impl IntoView {
    let members = move || {
        let members = MEMBERS.iter().map(member_of);
        members.collect_view()
    };
    let label_view = Callback::new(draw_member_label);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Reviewer"</FieldLabel>
            <Select label_view=label_view default_value="jenny">
                <SelectTrigger class="h-auto py-1.5 ps-1.5">
                    <SelectValue placeholder="Pick a reviewer" />
                </SelectTrigger>
                <SelectContent>{members}</SelectContent>
            </Select>
        </Field>
    }
}
