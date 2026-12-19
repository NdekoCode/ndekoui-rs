use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::{OWNERS, Owner, OwnerId};
use super::session::BulkMode;

/// What the bar offers arrives with a fade, since the bar changes width
/// around it.
const CHOICES: &str = "flex items-center gap-1 transition-opacity duration-200 starting:opacity-0";

const BAR: &str = "surface-raised pointer-events-auto flex h-11 max-w-full items-center gap-2 rounded-full ps-4 pe-1.5";

const COUNT: &str = "shrink-0 items-baseline gap-1 text-[13px] font-medium";

fn export_word_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Exported";
    }
    "Export"
}

/// On a narrow bar the names of the owners need the room the count takes
/// while one is picked.
fn count_visibility_of(is_picking_owner: bool) -> &'static str {
    if is_picking_owner {
        return "hidden @lg:flex";
    }
    "flex"
}

/// The count the bar shows: the live one, or the last one while the bar
/// leaves with nothing selected.
fn shown_count_of(count: usize, previous: Option<&usize>) -> usize {
    if count > 0 {
        return count;
    }
    previous.copied().unwrap_or(count)
}

/// The mode the bar shows: the live one, or the last one while the bar
/// leaves with nothing selected.
fn shown_mode_of(count: usize, mode: BulkMode, previous: Option<&BulkMode>) -> BulkMode {
    if count > 0 {
        return mode;
    }
    previous.copied().unwrap_or(mode)
}

#[component]
fn OwnerChoice(
    owner: &'static Owner,
    pressed: Signal<Option<&'static str>>,
    on_assign: Callback<OwnerId>,
) -> impl IntoView {
    let press_key = format!("owner-{}", owner.key);
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&["gap-1 px-1.5 @lg:gap-1.5", pressed_quiet_of(is_pressed)])
    });
    let label = format!("Assign to {}", owner.name);
    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            attr:data-bulk-owner=owner.key
            attr:aria-label=label
            on_click=move |_| on_assign.run(owner.id)
            class=class
        >
            <Avatar seed=owner.name class="size-4 @lg:size-5" />
            {owner.first_name}
        </Button>
    }
}

/// The bar keeps its place at the foot of the block whether it shows or
/// not, so selecting a row moves nothing. The owners are picked in the bar
/// itself: no layer opens over the table.
#[component]
pub fn BulkBar(
    count: Signal<usize>,
    mode: Signal<BulkMode>,
    is_exported: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_show_owners: Callback<()>,
    on_hide_owners: Callback<()>,
    on_assign: Callback<OwnerId>,
    on_export: Callback<()>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let has_selection = Signal::derive(move || count.get() > 0);
    let presence = use_presence(has_selection, motion);
    let shown_count =
        Memo::new(move |previous: Option<&usize>| shown_count_of(count.get(), previous));
    let shown_mode = Memo::new(move |previous: Option<&BulkMode>| {
        shown_mode_of(count.get(), mode.get(), previous)
    });
    let is_picking_owner = Signal::derive(move || shown_mode.get() == BulkMode::Owners);
    let count_value = Signal::derive(move || shown_count.get() as f64);
    let count_class = move || {
        let visibility = count_visibility_of(is_picking_owner.get());
        cn(&[COUNT, visibility])
    };
    let export_word = Signal::derive(move || export_word_of(is_exported.get()).to_string());
    let assign_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("assign");
        pressed_quiet_of(is_pressed).to_string()
    });
    let leave_owners_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let leaves = is_escape && is_picking_owner.get_untracked();
        if leaves {
            on_hide_owners.run(());
        }
    };
    let owner_choices = move || {
        let owners = OWNERS.iter();
        owners
            .map(|owner| view! { <OwnerChoice owner=owner pressed=pressed on_assign=on_assign /> })
            .collect_view()
    };
    let is_showing_actions = move || !is_picking_owner.get();

    view! {
        <div class="pointer-events-none sticky bottom-4 z-10 flex h-11 justify-center">
            <Show when=move || presence.is_mounted()>
                <section
                    aria-label="Selected accounts"
                    on:keydown=leave_owners_on_escape
                    class=BAR
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    <p class=count_class>
                        <MotionNumber value=count_value />
                        "selected"
                    </p>
                    <AnimatedSize axis=SizeAxis::Width>
                        <Show when=move || is_picking_owner.get()>
                            <div role="group" aria-label="Assign to" class=CHOICES>
                                <span class="text-muted-foreground hidden pe-1 text-xs @lg:inline">
                                    "Assign to"
                                </span>
                                {owner_choices}
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    attr:aria-label="Back to the actions"
                                    on_click=move |_| on_hide_owners.run(())
                                    class="text-muted-foreground"
                                >
                                    <XIcon />
                                </Button>
                            </div>
                        </Show>
                        <Show when=is_showing_actions>
                            <div class=CHOICES>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    attr:data-bulk-assign="true"
                                    on_click=move |_| on_show_owners.run(())
                                    class=assign_class
                                >
                                    "Assign owner"
                                </Button>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=move |_| on_export.run(())
                                >
                                    <Swap swap_key=export_word>{move || export_word.get()}</Swap>
                                </Button>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    attr:aria-label="Clear the selection"
                                    on_click=move |_| on_clear.run(())
                                    class="text-muted-foreground"
                                >
                                    <XIcon />
                                </Button>
                            </div>
                        </Show>
                    </AnimatedSize>
                </section>
            </Show>
        </div>
    }
}
