use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArchiveIcon, ArchiveRestoreIcon, CheckIcon, EllipsisIcon, EyeIcon, PencilIcon, Share2Icon,
};
use ndekoui_dioxus::position::Align;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionId {
    Edit,
    Share,
    Watch,
}

impl ActionId {
    fn key(self) -> &'static str {
        match self {
            Self::Edit => "edit",
            Self::Share => "share",
            Self::Watch => "watch",
        }
    }
}

/// Edit stays in the row the longest, Watch folds first.
const BY_PRIORITY: &[ActionId] = &[ActionId::Edit, ActionId::Share, ActionId::Watch];

/// In the row the primary action sits at the end, next to More.
const ROW_ORDER: &[ActionId] = &[ActionId::Watch, ActionId::Share, ActionId::Edit];

/// The measuring copies stay out of the tab order.
const UNREACHABLE: i32 = -1;

const ROW: &str = "flex shrink-0 items-center gap-2 transition-opacity duration-150";

/// Counts how many actions fit beside the title each time the row or the measuring copies change
/// size, and sends the count. The title keeps at least 160px of the row (less the row's 12px
/// gap), each action takes its measured width and the 8px gap, More always stays, and the actions
/// fit in the order Edit, Share, Watch. It takes the block's autoplay mark, finds the measuring
/// copies by their `data-measure` and the row two levels above them, and stops at its next
/// message.
const FIT_ACTIONS: &str = r#"
const mark = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const measure = root?.querySelector('[data-measure="more"]')?.parentElement;
const row = measure?.parentElement?.parentElement;
if (!measure || !row) {
  await dioxus.recv();
  return;
}
const widthOf = (key) => {
  const element = measure.querySelector(`[data-measure="${key}"]`);
  return element?.offsetWidth ?? 0;
};
const fit = () => {
  const budget = row.clientWidth - 160 - 12;
  let used = widthOf("more");
  let count = 0;
  for (const id of ["edit", "share", "watch"]) {
    const next = used + 8 + widthOf(id);
    if (next > budget) {
      break;
    }
    used = next;
    count += 1;
  }
  dioxus.send(count);
};
const observer = new ResizeObserver(fit);
observer.observe(row);
observer.observe(measure);
await dioxus.recv();
observer.disconnect();
"#;

fn is_in_row(id: ActionId, visible_count: usize) -> bool {
    let shown = &BY_PRIORITY[..visible_count];
    shown.contains(&id)
}

fn watch_label_of(is_watching: bool) -> &'static str {
    if is_watching {
        return "Watching";
    }
    "Watch"
}

fn variant_of(id: ActionId) -> ButtonVariant {
    if id == ActionId::Edit {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

/// The row hides until it knows how many actions fit, so nothing jumps.
fn unmeasured_of(is_measured: bool) -> &'static str {
    if is_measured {
        return "";
    }
    "opacity-0"
}

fn share_icon_of(is_link_copied: bool) -> Element {
    if is_link_copied {
        return rsx! {
            CheckIcon {}
        };
    }
    rsx! {
        Share2Icon {}
    }
}

fn watch_icon_of(is_watching: bool) -> Element {
    if is_watching {
        return rsx! {
            CheckIcon {}
        };
    }
    rsx! {
        EyeIcon {}
    }
}

/// What the actions show and run, the same in the row and in the menu.
#[derive(Clone, Copy)]
struct Actions {
    is_watching: bool,
    is_link_copied: bool,
    on_edit: EventHandler<()>,
    on_share: EventHandler<()>,
    on_watch: EventHandler<()>,
}

impl Actions {
    fn handler_of(self, id: ActionId) -> EventHandler<()> {
        match id {
            ActionId::Edit => self.on_edit,
            ActionId::Share => self.on_share,
            ActionId::Watch => self.on_watch,
        }
    }

    fn label_of(self, id: ActionId) -> &'static str {
        match id {
            ActionId::Edit => "Edit",
            ActionId::Share => "Share",
            ActionId::Watch => watch_label_of(self.is_watching),
        }
    }

    fn glyph_of(self, id: ActionId) -> Element {
        match id {
            ActionId::Edit => rsx! {
                PencilIcon {}
            },
            ActionId::Share => {
                let swap_key = self.is_link_copied.to_string();
                rsx! {
                    Swap { swap_key, {share_icon_of(self.is_link_copied)} }
                }
            }
            ActionId::Watch => {
                let swap_key = self.is_watching.to_string();
                rsx! {
                    Swap { swap_key, {watch_icon_of(self.is_watching)} }
                }
            }
        }
    }
}

fn row_button_of(id: ActionId, actions: Actions) -> Element {
    let variant = variant_of(id);
    let handler = actions.handler_of(id);
    let label = actions.label_of(id);
    let key = id.key();
    rsx! {
        Button {
            key: "{key}",
            r#type: "button",
            variant,
            "data-action": key,
            onclick: move |_| handler.call(()),
            {actions.glyph_of(id)}
            "{label}"
        }
    }
}

fn folded_item_of(id: ActionId, actions: Actions) -> Element {
    let handler = actions.handler_of(id);
    let label = actions.label_of(id);
    let key = id.key();
    rsx! {
        DropdownMenuItem { key: "{key}", onclick: move |_| handler.call(()),
            {actions.glyph_of(id)}
            "{label}"
        }
    }
}

fn archive_item_of(is_archived: bool, on_archive: EventHandler<()>) -> Element {
    if is_archived {
        return rsx! {
            DropdownMenuItem { onclick: move |_| on_archive.call(()),
                ArchiveRestoreIcon {}
                "Restore project"
            }
        };
    }
    rsx! {
        DropdownMenuItem {
            variant: DropdownMenuItemVariant::Destructive,
            onclick: move |_| on_archive.call(()),
            ArchiveIcon {}
            "Archive project"
        }
    }
}

/// Takes each count the script sends.
async fn take_counts(
    mut script: Eval,
    mut visible_count: Signal<usize>,
    mut is_measured: Signal<bool>,
) {
    loop {
        let received = script.recv::<usize>().await;
        let Ok(count) = received else {
            return;
        };
        visible_count.set(count);
        is_measured.set(true);
    }
}

fn fit_actions(mark: String, visible_count: Signal<usize>, is_measured: Signal<bool>) -> Eval {
    let running = document::eval(FIT_ACTIONS);
    let _ = running.send(mark);
    spawn(take_counts(running, visible_count, is_measured));
    running
}

/// Tells the script to stop counting.
fn stop_fitting(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// The header's actions: as many as fit beside the title stay in the row, Edit the longest, and
/// the others fold into More, which also archives or restores the project.
#[component]
pub fn HeaderActions(
    /// The block's autoplay mark, which finds the row the title shares with the actions: its
    /// width decides how many actions stay out.
    mark: Option<String>,
    is_watching: bool,
    is_link_copied: bool,
    is_archived: bool,
    on_edit: EventHandler<()>,
    on_share: EventHandler<()>,
    on_watch: EventHandler<()>,
    on_archive: EventHandler<()>,
) -> Element {
    let visible_count = use_signal(|| BY_PRIORITY.len());
    let is_measured = use_signal(|| false);
    let mut fitting = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    let fit = use_reactive((&mark,), move |(mark,)| {
        stop_fitting(fitting);
        let Some(mark) = mark else {
            return;
        };
        let running = fit_actions(mark, visible_count, is_measured);
        fitting.set(Some(running));
    });
    use_effect(fit);
    use_drop(move || stop_fitting(fitting));
    let actions = Actions {
        is_watching,
        is_link_copied,
        on_edit,
        on_share,
        on_watch,
    };
    let count = visible_count();
    let folded = &BY_PRIORITY[count..];
    let has_folded = !folded.is_empty();
    let unmeasured = unmeasured_of(is_measured());
    let row_class = cn(&[ROW, unmeasured]);
    let more_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    rsx! {
        div { class: row_class,
            for id in ROW_ORDER.iter() {
                if is_in_row(*id, count) {
                    {row_button_of(*id, actions)}
                }
            }
            DropdownMenu {
                DropdownMenuTrigger {
                    class: more_class,
                    "data-action": "more",
                    aria_label: "More actions",
                    EllipsisIcon {}
                }
                DropdownMenuContent { align: Align::End, class: "min-w-48",
                    for id in folded.iter() {
                        {folded_item_of(*id, actions)}
                    }
                    if has_folded {
                        DropdownMenuSeparator {}
                    }
                    {archive_item_of(is_archived, on_archive)}
                }
            }
        }
        div {
            aria_hidden: "true",
            class: "pointer-events-none absolute top-0 left-0 h-0 w-0 overflow-hidden",
            div { inert: true, class: "invisible flex w-max gap-2",
                Button {
                    r#type: "button",
                    tabindex: UNREACHABLE,
                    "data-measure": "edit",
                    PencilIcon {}
                    "Edit"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    tabindex: UNREACHABLE,
                    "data-measure": "share",
                    Share2Icon {}
                    "Share"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    tabindex: UNREACHABLE,
                    "data-measure": "watch",
                    EyeIcon {}
                    "Watching"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    tabindex: UNREACHABLE,
                    "data-measure": "more",
                    aria_label: "More actions",
                    EllipsisIcon {}
                }
            }
        }
    }
}
