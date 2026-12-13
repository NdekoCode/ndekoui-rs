use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    CheckIcon, CircleAlertIcon, CopyIcon, EllipsisIcon, RotateCcwIcon, UserMinusIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::parts::people::{Member, Role, member_by_id};
use super::parts::presence_avatar::PresenceAvatar;
use super::parts::role_menu::RoleMenu;
use super::parts::swap::Swap;

const COPIED_RESET_MS: u64 = 1600;

const ARRIVE: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const LEAVE: Transition = Transition::tween(0.12, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Email copied";
    }
    "Copy email"
}

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground" /> }.into_any();
    }
    view! { <CopyIcon /> }.into_any()
}

fn member() -> Member {
    member_by_id("sana")
}

/// The task the member is on, from medium screens up.
#[component]
fn CurrentTask() -> impl IntoView {
    view! {
        <div class="hidden min-w-0 flex-col items-end gap-0.5 md:flex">
            <span class="flex min-w-0 items-center gap-1.5">
                <span
                    role="img"
                    aria-label="Bug"
                    class="gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px] [--gem:var(--destructive)]"
                >
                    <CircleAlertIcon stroke_width=2.5 class="size-2.5" />
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">"FRN-152"</span>
                <span class="max-w-40 truncate text-[13px]">"Photo sync drops captions"</span>
            </span>
            <span class="text-muted-foreground text-xs">
                "Today " <span class="text-foreground tabular-nums">"2h 05m"</span>
            </span>
        </div>
    }
}

/// The member with their task, their role and a menu of actions.
#[component]
fn MemberDetails(role: RwSignal<Role>, on_remove: Callback<()>) -> impl IntoView {
    let member = member();
    let is_copied = RwSignal::new(false);
    let copy_key = Signal::derive(move || is_copied.get().to_string());
    let copy_email = move |_| {
        is_copied.set(true);
        start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
    };
    let more_label = format!("More actions for {}", member.name);
    let more_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "text-muted-foreground",
    ]);
    view! {
        <div class="flex items-center gap-3">
            <PresenceAvatar member=member />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] leading-5 font-medium">{member.name}</p>
                <p class="text-muted-foreground truncate text-xs">{member.title}</p>
            </div>
            <CurrentTask />
            <RoleMenu role=role member_name=member.name on_change=move |next| role.set(next) />
            <DropdownMenu>
                <DropdownMenuTrigger attr:aria-label=more_label class=more_class>
                    <EllipsisIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-52">
                    <DropdownMenuItem close_on_click=false on_click=copy_email>
                        <Swap swap_key=copy_key>{move || copy_glyph_of(is_copied.get())}</Swap>
                        {move || copy_label_of(is_copied.get())}
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem
                        variant=DropdownMenuItemVariant::Destructive
                        on_click=move |_| on_remove.run(())
                    >
                        <UserMinusIcon />
                        "Remove from team"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

/// What stays once the member is removed, with a way back.
#[component]
fn RemovedNotice(on_undo: Callback<()>) -> impl IntoView {
    let member = member();
    view! {
        <div class="flex min-h-9 items-center gap-3">
            <p class="text-muted-foreground min-w-0 flex-1 text-[13px]">
                <span class="text-foreground font-medium">{member.name}</span>
                " was removed from Atlas Redesign. Open tasks stay assigned to Sana"
            </p>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=move |_| on_undo.run(())>
                <RotateCcwIcon />
                "Undo"
            </Button>
        </div>
    }
}

fn content_of(is_removed: bool, role: RwSignal<Role>, removed: RwSignal<bool>) -> AnyView {
    if is_removed {
        let undo = Callback::new(move |()| removed.set(false));
        return view! { <RemovedNotice on_undo=undo /> }.into_any();
    }
    let remove = Callback::new(move |()| removed.set(true));
    view! { <MemberDetails role=role on_remove=remove /> }.into_any()
}

/// The row or its removal notice, entering, at rest or leaving.
#[component]
fn RowState(
    is_removed: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    role: RwSignal<Role>,
    removed: RwSignal<bool>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content_of(is_removed, role, removed)}
        </div>
    }
}

/// One member with presence on the avatar, the current task and time
/// today, a role menu, and removal that turns into Undo.
#[component]
pub fn Teams03() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let role = RwSignal::new(member().role);
    let removed = RwSignal::new(false);
    let motion = Signal::derive(move || variants_of(should_reduce_motion.get()));
    let list = use_swap(removed, |is_removed: &bool| *is_removed);
    view! {
        <div class="bg-card hairline-ring ring-border w-full max-w-[36rem] rounded-xl px-3 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <AnimatedSize>
                <div aria-live="polite" class="relative">
                    <For each=move || list.rows() key=|row| row.key let:row>
                        <RowState
                            is_removed=row.item
                            presence=row.presence
                            motion=motion
                            role=role
                            removed=removed
                        />
                    </For>
                </div>
            </AnimatedSize>
        </div>
    }
}
