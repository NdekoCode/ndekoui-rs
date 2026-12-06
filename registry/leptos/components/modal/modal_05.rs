use leptos::prelude::*;
use ndekoui_leptos::icons::{GlobeIcon, LayersIcon, LinkIcon, LockIcon, UsersIcon};
use ndekoui_leptos::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

fn glyph_of(glyph: AccessGlyph) -> AnyView {
    match glyph {
        AccessGlyph::Lock => view! { <LockIcon class=GLYPH /> }.into_any(),
        AccessGlyph::Users => view! { <UsersIcon class=GLYPH /> }.into_any(),
        AccessGlyph::Globe => view! { <GlobeIcon class=GLYPH /> }.into_any(),
    }
}

/// The tint behind the picked choice; it travels to the next one picked.
#[component]
fn AccessTint(travel: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || morph_of(should_reduce_motion.get()));
    let tint = use_travel(travel, transition);
    view! { <span node_ref=tint.node() aria-hidden="true" class=TINT></span> }
}

#[component]
fn AccessRow(
    option: AccessOption,
    #[prop(into)] is_picked: Signal<bool>,
    travel: TravelGroup,
) -> impl IntoView {
    view! {
        <label class=ROW>
            <Show when=move || is_picked.get()>
                <AccessTint travel=travel />
            </Show>
            <span class=KEYCAP>{glyph_of(option.glyph)}</span>
            <span class="relative flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="text-[13px] font-medium">{option.label}</span>
                <span class="text-muted-foreground text-xs">{option.line}</span>
            </span>
            <RadioGroupItem value=option.value.value() class="relative" />
        </label>
    }
}

#[component]
fn PeopleWithAccess() -> impl IntoView {
    let invited = invited_people();
    let shown = &invited[..SHOWN_AVATARS];
    let hidden_count = invited.len() - SHOWN_AVATARS;
    let has_hidden = hidden_count > 0;
    let hidden_label = format!("+{hidden_count}");
    let overflow = has_hidden.then(|| view! { <span class=OVERFLOW_CHIP>{hidden_label}</span> });
    view! {
        <div class="flex items-center gap-3">
            <div class="flex -space-x-2">
                <For each=move || shown.iter().copied() key=|person| person.id let:person>
                    <PersonAvatar person=person size=AvatarSize::Sm class=AVATAR_RING />
                </For>
                {overflow}
            </div>
            <p class="text-muted-foreground min-w-0 text-xs">{invited_summary()}</p>
        </div>
    }
}

#[component]
fn ShareProject() -> impl IntoView {
    let access = RwSignal::new(GeneralAccess::Invited);
    let link_level = RwSignal::new("view");
    let travel = use_travel_group();
    let group_label_id = use_id();
    let labelled_by = group_label_id.clone();
    let is_open_beyond_invites = move || access.get() != GeneralAccess::Invited;
    let audience = Signal::derive(move || audience_of(access.get()));
    let audience_line = move || format!("{} can", audience.get());
    let access_value = Signal::derive(move || access.get().value().to_string());
    let change_access = move |value: String| {
        let next = general_access_of(&value);
        if let Some(next) = next {
            access.set(next);
        }
    };
    let change_link_level = move |level: &'static str| link_level.set(level);
    let row_of = move |option: AccessOption| {
        let value = option.value;
        let is_picked = Signal::derive(move || access.get() == value);
        view! { <AccessRow option=option is_picked=is_picked travel=travel /> }
    };
    let title = format!("Share {PROJECT_NAME}");
    let link_text = format!("https://{PROJECT_LINK}");
    view! {
        <div class="flex flex-col gap-3">
            <span class="gem-plate flex size-10 items-center justify-center rounded-xl [--gem:var(--info)]">
                <LayersIcon class="size-5" stroke_width=2.25 />
            </span>
            <ModalHeader>
                <ModalTitle>{title}</ModalTitle>
                <ModalDescription>
                    "Pick who can open the project, then send them the link"
                </ModalDescription>
            </ModalHeader>
        </div>
        <div class="flex flex-col gap-2">
            <p id=group_label_id class="text-[13px] font-medium">
                "Who can open it"
            </p>
            <RadioGroup
                attr:aria-labelledby=labelled_by
                value=access_value
                on_value_change=change_access
                class=ACCESS_GROUP
            >
                <For each=access_options key=|option| option.value let:option>
                    {row_of(option)}
                </For>
            </RadioGroup>
            <AnimatedSize>
                <Show when=is_open_beyond_invites>
                    <div class="flex items-center justify-between gap-3 pt-1 pl-3">
                        <Swap
                            swap_key=audience
                            kind=SwapKind::Label
                            class="text-muted-foreground flex min-w-0 text-xs"
                        >
                            {audience_line}
                        </Swap>
                        <RoleSelect
                            label="What people who open the link can do"
                            value=link_level
                            options=link_levels()
                            on_value_change=change_link_level
                        />
                    </div>
                </Show>
            </AnimatedSize>
        </div>
        <div class="bg-foreground/[0.03] flex items-center gap-3 rounded-xl p-2 pl-3">
            <LinkIcon class="text-muted-foreground size-4 shrink-0" />
            <p class="text-muted-foreground min-w-0 flex-1 truncate text-[13px]">{PROJECT_LINK}</p>
            <CopyButton text=link_text label="Copy link" announcement="Project link copied" />
        </div>
        <PeopleWithAccess />
        <ModalFooter>
            <ModalCloseButton>"Done"</ModalCloseButton>
        </ModalFooter>
    }
}

/// Sharing a project: who can open it, with a tint that travels to the
/// picked choice, what the link allows, and the link to copy.
#[component]
pub fn Modal05() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the share dialog" size=ModalSize::Md>
            <ShareProject />
        </ModalPreview>
    }
}
