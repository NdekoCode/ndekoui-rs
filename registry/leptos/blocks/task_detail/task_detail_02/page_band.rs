use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, CheckIcon, ChevronDownIcon, ChevronUpIcon, CopyIcon, EllipsisIcon, GitForkIcon,
    LinkIcon, StarIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipTrigger,
    use_tooltip_handle,
};

use super::data::{ParentTask, TaskDetail};
use super::detail_model::{current_user, key_of, task_url_of};
use super::motion_parts::Swap;
use super::task_glyphs::IssueTypeGem;
use super::use_copied::{copy_with_toast, use_copied};

/// What the shared tooltip of the step buttons says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskStepHint {
    label: &'static str,
    shortcut: &'static str,
}

const PREVIOUS_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Previous task",
    shortcut: "K",
};

const NEXT_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Next task",
    shortcut: "J",
};

/// How many words of the title the branch name keeps.
const BRANCH_WORDS: usize = 5;

fn hint_label_of(hint: TaskStepHint) -> impl IntoView {
    view! {
        {hint.label}
        " "
        <Kbd>{hint.shortcut}</Kbd>
    }
}

fn is_slug_char(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    is_letter || is_digit
}

fn is_slug_split(character: char) -> bool {
    !is_slug_char(character)
}

/// The title's first words, lowercase and joined by dashes.
fn slug_of(title: &str) -> String {
    let lowered = title.to_lowercase();
    let pieces = lowered.split(is_slug_split);
    let words = pieces.filter(|word| !word.is_empty());
    let first_words = words.take(BRANCH_WORDS);
    let first_words: Vec<&str> = first_words.collect();
    first_words.join("-")
}

/// The git branch for the task: its owner, key and title.
fn branch_name_of(task: &TaskDetail) -> String {
    let owner = current_user().id;
    let key = key_of(task.number);
    let lowered_key = key.to_lowercase();
    let slug = slug_of(task.title);
    format!("{owner}/{lowered_key}-{slug}")
}

fn number_face_of(is_copied: bool, label: String) -> AnyView {
    if is_copied {
        return view! { <span>"Copied"</span> }.into_any();
    }
    view! { <span class="tabular-nums">{label}</span> }.into_any()
}

/// The task's key, which says "Copied" for a moment once copied.
#[component]
fn NumberLabel(
    #[prop(into)] is_copied: Signal<bool>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let swap_key = Signal::derive(move || is_copied.get().to_string());
    let face = move || number_face_of(is_copied.get(), label.get());
    view! {
        <AnimatedSize axis=SizeAxis::Width>
            <Swap swap_key=swap_key>{face}</Swap>
        </AnimatedSize>
    }
}

fn favourite_label_of(is_favourite: bool) -> &'static str {
    if is_favourite {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn star_stroke_of(is_favourite: bool) -> f64 {
    if is_favourite {
        return 2.25;
    }
    1.75
}

fn star_class_of(is_favourite: bool) -> String {
    if is_favourite {
        return "text-warning".to_string();
    }
    String::new()
}

fn link_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn link_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground" /> }.into_any();
    }
    view! { <LinkIcon /> }.into_any()
}

fn parent_crumb_of(parent: ParentTask) -> impl IntoView {
    view! {
        <span class="text-muted-foreground hidden min-w-0 items-center gap-1.5 text-[13px] @2xl:flex">
            <span aria-hidden="true">"/"</span>
            <span class="shrink-0 tabular-nums">{key_of(parent.number)}</span>
            <span class="truncate">{parent.title}</span>
        </span>
    }
}

fn place_label_of(position: usize, total: usize) -> String {
    format!("{position} / {total}")
}

/// The page's top bar: the way back, the task's type, key and parent,
/// where it stands in the list, arrows that walk it, a favourite star, a
/// copy of its link and a menu of other copies.
#[component]
pub fn PageBand(
    #[prop(into)] task: Signal<TaskDetail>,
    #[prop(into)] position: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
    #[prop(into)] is_favourite: Signal<bool>,
    on_toggle_favourite: Callback<()>,
    on_previous: Callback<()>,
    on_next: Callback<()>,
) -> impl IntoView {
    let number_copy = use_copied();
    let link_copy = use_copied();
    let number = Memo::new(move |_| task.with(|current| current.number));
    let key = Signal::derive(move || key_of(number.get()));
    let link = Signal::derive(move || task_url_of(number.get()));
    let is_first = Signal::derive(move || position.get() <= 1);
    let is_last = Signal::derive(move || position.get() >= total.get());
    let step_hint = use_tooltip_handle::<TaskStepHint>();
    let hint = move || {
        let payload = step_hint.payload();
        payload.map(hint_label_of)
    };
    let gem = move || {
        let kind = task.with(|current| current.kind);
        view! { <IssueTypeGem kind=kind class="ms-1" /> }
    };
    let parent_crumb = move || {
        let parent = task.with(|current| current.parent);
        parent.map(parent_crumb_of)
    };
    let copy_number_label = move || format!("Copy {}", key.get());
    let copy_number = move |_: ev::MouseEvent| number_copy.copy(key.get_untracked());
    let place_label = move || place_label_of(position.get(), total.get());
    let favourite_label = move || favourite_label_of(is_favourite.get());
    let favourite_pressed = move || is_favourite.get().to_string();
    let favourite_key = Signal::derive(move || is_favourite.get().to_string());
    let star_class = Signal::derive(move || star_class_of(is_favourite.get()));
    let star_stroke = Signal::derive(move || star_stroke_of(is_favourite.get()));
    let is_link_copied = link_copy.is_copied;
    let link_label = move || link_label_of(is_link_copied.get());
    let link_key = Signal::derive(move || is_link_copied.get().to_string());
    let link_glyph = move || link_glyph_of(is_link_copied.get());
    let copy_link = move |_: ev::MouseEvent| link_copy.copy(link.get_untracked());
    let copy_id_from_menu = move |_: ev::MouseEvent| {
        let copied_key = key.get_untracked();
        let confirmation = format!("{copied_key} copied");
        copy_with_toast(copied_key, confirmation);
    };
    let copy_link_from_menu = move |_: ev::MouseEvent| {
        let copied_link = link.get_untracked();
        copy_with_toast(copied_link, "Link copied".to_string());
    };
    let copy_branch_from_menu = move |_: ev::MouseEvent| {
        let branch = task.with_untracked(branch_name_of);
        copy_with_toast(branch, "Branch name copied".to_string());
    };
    let toggle_favourite = move |_: ev::MouseEvent| on_toggle_favourite.run(());
    let previous = move |_: ev::MouseEvent| on_previous.run(());
    let next = move |_: ev::MouseEvent| on_next.run(());
    let ghost_class = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let icon_button = cn(&[&ghost_class]);
    let previous_class = icon_button.clone();
    let next_class = icon_button.clone();
    view! {
        <div class="hairline-b border-border flex h-11 shrink-0 items-center gap-1 px-2 sm:px-3">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                href="#"
                attr:aria-label="Back to tasks"
            >
                <ArrowLeftIcon />
            </Button>
            {gem}
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label=copy_number_label
                on_click=copy_number
                class="px-2 text-[13px]"
            >
                <NumberLabel is_copied=number_copy.is_copied label=key />
            </Button>
            {parent_crumb}
            <div class="ms-auto flex shrink-0 items-center gap-1">
                <span class="text-muted-foreground me-1 text-xs tabular-nums">{place_label}</span>
                <TooltipTrigger
                    handle=step_hint
                    payload=TooltipPayload::new(PREVIOUS_TASK_HINT)
                    close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                    class=previous_class
                    button_disabled=is_first
                    on_click=previous
                    attr:aria-label="Previous task"
                >
                    <ChevronUpIcon />
                </TooltipTrigger>
                <TooltipTrigger
                    handle=step_hint
                    payload=TooltipPayload::new(NEXT_TASK_HINT)
                    close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                    class=next_class
                    button_disabled=is_last
                    on_click=next
                    attr:aria-label="Next task"
                >
                    <ChevronDownIcon />
                </TooltipTrigger>
                <Tooltip handle=step_hint>
                    <TooltipContent glide=true>{hint}</TooltipContent>
                </Tooltip>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=favourite_label
                    attr:aria-pressed=favourite_pressed
                    on_click=toggle_favourite
                >
                    <Swap swap_key=favourite_key>
                        <StarIcon class=star_class stroke_width=star_stroke />
                    </Swap>
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=link_label
                    on_click=copy_link
                >
                    <Swap swap_key=link_key>{link_glyph}</Swap>
                </Button>
                <DropdownMenu>
                    <DropdownMenuTrigger class=icon_button attr:aria-label="More actions">
                        <EllipsisIcon />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-52">
                        <DropdownMenuItem on_click=copy_id_from_menu>
                            <CopyIcon />
                            "Copy ID"
                        </DropdownMenuItem>
                        <DropdownMenuItem on_click=copy_link_from_menu>
                            <LinkIcon />
                            "Copy link"
                        </DropdownMenuItem>
                        <DropdownMenuItem on_click=copy_branch_from_menu>
                            <GitForkIcon />
                            "Copy branch name"
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </div>
    }
}
