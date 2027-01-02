use gpui::ClickEvent;
use ndekoui_gpui::icons::{
    ArrowLeftIcon, CheckIcon, ChevronDownIcon, ChevronUpIcon, CopyIcon, EllipsisIcon, GitForkIcon,
    LinkIcon, StarIcon,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipStore,
    TooltipTrigger, use_tooltip_handle,
};

use super::data::TaskDetail;
use super::detail_model::{current_user, key_of, task_url_of};
use super::motion_parts::Swap;
use super::task_glyphs::IssueTypeGem;
use super::use_copied::{copy_with_toast, use_copied};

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

const BRANCH_WORDS: usize = 5;

fn is_slug_char(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    is_letter || is_digit
}

fn is_slug_split(character: char) -> bool {
    !is_slug_char(character)
}

fn slug_of(title: &str) -> String {
    let lowered = title.to_lowercase();
    let pieces = lowered.split(is_slug_split);
    let words = pieces.filter(|word| !word.is_empty());
    let first_words = words.take(BRANCH_WORDS);
    let first_words: Vec<&str> = first_words.collect();
    first_words.join("-")
}

fn branch_name_of(task: &TaskDetail) -> String {
    let owner = current_user().id;
    let key = key_of(task.number);
    let lowered_key = key.to_lowercase();
    let slug = slug_of(task.title);
    format!("{owner}/{lowered_key}-{slug}")
}

struct NumberLabel {
    key: Key,
    is_copied: bool,
    label: String,
}

component!(NumberLabel);

impl NumberLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_copied: false,
            label: String::new(),
        }
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for NumberLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_copied, label, ..
        } = self;

        AnimatedSize::new().axis(SizeAxis::Width).child(
            Swap::new()
                .swap_key(is_copied.to_string())
                .content(move || {
                    if is_copied {
                        div().child("Copied").into_any_element()
                    } else {
                        div()
                            .look(Look::new().tabular())
                            .child(label.clone())
                            .into_any_element()
                    }
                }),
        )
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

fn star_look_of(is_favourite: bool) -> Look {
    if is_favourite {
        return Look::new().text_color(theme().warning);
    }
    Look::new()
}

fn link_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

pub struct PageBand {
    key: Key,
    task: TaskDetail,
    position: usize,
    total: usize,
    is_favourite: bool,
    on_toggle_favourite: EventHandler<()>,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
}

component!(PageBand);

#[allow(dead_code)]
impl PageBand {
    #[track_caller]
    pub fn new(task: TaskDetail) -> Self {
        Self {
            key: Key::here(),
            task,
            position: 0,
            total: 0,
            is_favourite: false,
            on_toggle_favourite: Callback::new(|_| {}),
            on_previous: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    pub fn is_favourite(mut self, is_favourite: bool) -> Self {
        self.is_favourite = is_favourite;
        self
    }

    pub fn on_toggle_favourite(mut self, on_toggle_favourite: impl Fn(()) + 'static) -> Self {
        self.on_toggle_favourite = Callback::new(on_toggle_favourite);
        self
    }

    pub fn on_previous(mut self, on_previous: impl Fn(()) + 'static) -> Self {
        self.on_previous = Callback::new(on_previous);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for PageBand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            position,
            total,
            is_favourite,
            on_toggle_favourite,
            on_previous,
            on_next,
            ..
        } = self;

        let number_copy = use_copied(window, cx);
        let link_copy = use_copied(window, cx);
        let is_number_copied = (number_copy.is_copied)();
        let is_link_copied = (link_copy.is_copied)();
        let key = key_of(task.number);
        let link = task_url_of(task.number);
        let branch = branch_name_of(&task);
        let is_first = position <= 1;
        let is_last = position >= total;
        let step_hint = use_tooltip_handle::<TaskStepHint>(window, cx);
        let hint = step_hint.payload();
        let ghost_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let icon_button = ghost_look;
        let copy_number_label = format!("Copy {key}");
        let copy_number = {
            let copied_key = key.clone();
            move |_: ClickEvent| number_copy.copy(copied_key.clone())
        };
        let copy_link = {
            let copied_link = link.clone();
            move |_: ClickEvent| link_copy.copy(copied_link.clone())
        };
        let copy_id_from_menu = {
            let copied_key = key.clone();
            move |_: ClickEvent| {
                let confirmation = format!("{copied_key} copied");
                copy_with_toast(copied_key.clone(), confirmation);
            }
        };
        let copy_link_from_menu = move |_: ClickEvent| {
            copy_with_toast(link.clone(), "Link copied".to_string());
        };
        let copy_branch_from_menu = move |_: ClickEvent| {
            copy_with_toast(branch.clone(), "Branch name copied".to_string());
        };
        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .flex()
                    .h_11()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .sm(|look| look.px_3()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .href("#")
                    .aria_label("Back to tasks")
                    .child(ArrowLeftIcon::new()),
            )
            .child(IssueTypeGem::new(task.kind).look(Look::new().ml_1()))
            .child(
                Button::new()
                    .look(Look::new().px_2().text_size(px(13.0)))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .aria_label(copy_number_label)
                    .on_click(copy_number)
                    .child(
                        NumberLabel::new()
                            .is_copied(is_number_copied)
                            .label(key.clone()),
                    ),
            )
            .when_some(task.parent, |element, parent| {
                element.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .hidden()
                                .min_w_0()
                                .items_center()
                                .gap_1p5()
                                .text_size(px(13.0))
                                .at_container(px(672.0), |look| look.flex()),
                        )
                        .child(div().look(Look::new()).data("aria-hidden", true).child("/"))
                        .child(
                            div()
                                .look(Look::new().flex_shrink_0().tabular())
                                .child(key_of(parent.number)),
                        )
                        .child(div().look(Look::new().truncate()).child(parent.title)),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .ml_auto()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mr_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{position} / {total}")),
                    )
                    .child(
                        TooltipTrigger::new()
                            .look(icon_button.clone())
                            .handle(TooltipStore::from(step_hint))
                            .payload(TooltipPayload::new(PREVIOUS_TASK_HINT))
                            .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                            .button_disabled(is_first)
                            .aria_label("Previous task")
                            .on_click(move |_| on_previous.call(()))
                            .child(ChevronUpIcon::new()),
                    )
                    .child(
                        TooltipTrigger::new()
                            .look(icon_button.clone())
                            .handle(TooltipStore::from(step_hint))
                            .payload(TooltipPayload::new(NEXT_TASK_HINT))
                            .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
                            .button_disabled(is_last)
                            .aria_label("Next task")
                            .on_click(move |_| on_next.call(()))
                            .child(ChevronDownIcon::new()),
                    )
                    .child(
                        Tooltip::new().handle(TooltipStore::from(step_hint)).child(
                            TooltipContent::new()
                                .glide(true)
                                .when_some(hint, |parent, hint| {
                                    parent
                                        .child(format!("{} ", hint.label))
                                        .child(Kbd::new().child(hint.shortcut.to_string()))
                                }),
                        ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(favourite_label_of(is_favourite))
                            .aria_pressed(is_favourite)
                            .on_click(move |_| on_toggle_favourite.call(()))
                            .child(Swap::new().swap_key(is_favourite.to_string()).content(
                                move || {
                                    StarIcon::new()
                                        .look(star_look_of(is_favourite))
                                        .stroke_width(star_stroke_of(is_favourite) as f32)
                                },
                            )),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(link_label_of(is_link_copied))
                            .on_click(copy_link)
                            .child(Swap::new().swap_key(is_link_copied.to_string()).content(
                                move || {
                                    if is_link_copied {
                                        CheckIcon::new()
                                            .look(
                                                Look::new().text_color(theme().success_foreground),
                                            )
                                            .into_any_element()
                                    } else {
                                        LinkIcon::new().into_any_element()
                                    }
                                },
                            )),
                    )
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(icon_button)
                                    .aria_label("More actions")
                                    .child(EllipsisIcon::new()),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().w(rems(13.0)))
                                    .align(Align::End)
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(copy_id_from_menu)
                                            .child(CopyIcon::new())
                                            .child("Copy ID"),
                                    )
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(copy_link_from_menu)
                                            .child(LinkIcon::new())
                                            .child("Copy link"),
                                    )
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(copy_branch_from_menu)
                                            .child(GitForkIcon::new())
                                            .child("Copy branch name"),
                                    ),
                            ),
                    ),
            )
    }
}
