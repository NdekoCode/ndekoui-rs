use leptos::ev::MouseEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Element, HtmlElement, ResizeObserver};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArchiveIcon, ArchiveRestoreIcon, CheckIcon, EllipsisIcon, EyeIcon, PencilIcon, Share2Icon,
};
use ndekoui_leptos::position::Align;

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

/// The title keeps at least this much of the row before an action gives way.
const TITLE_MIN_PX: i32 = 160;

const ROW_GAP_PX: i32 = 12;

const ACTION_GAP_PX: i32 = 8;

/// The measuring copies stay out of the tab order.
const UNREACHABLE: i32 = -1;

const ROW: &str = "flex shrink-0 items-center gap-2 transition-opacity duration-150";

fn width_of(measure: &Element, key: &str) -> i32 {
    let selector = format!("[data-measure=\"{key}\"]");
    let found = measure.query_selector(&selector).ok().flatten();
    let Some(found) = found else {
        return 0;
    };
    let Ok(element) = found.dyn_into::<HtmlElement>() else {
        return 0;
    };
    element.offset_width()
}

fn count_that_fits(measure: &Element, budget: i32) -> usize {
    let mut used = width_of(measure, "more");
    let mut count = 0;
    for id in BY_PRIORITY {
        let width = width_of(measure, id.key());
        let next = used + ACTION_GAP_PX + width;
        if next > budget {
            break;
        }
        used = next;
        count += 1;
    }
    count
}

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

fn share_icon_of(is_link_copied: bool) -> AnyView {
    if is_link_copied {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <Share2Icon /> }.into_any()
}

fn watch_icon_of(is_watching: bool) -> AnyView {
    if is_watching {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <EyeIcon /> }.into_any()
}

/// What the actions show and run, the same in the row and in the menu.
#[derive(Clone, Copy)]
struct Actions {
    is_watching: Signal<bool>,
    is_link_copied: Signal<bool>,
    on_edit: Callback<()>,
    on_share: Callback<()>,
    on_watch: Callback<()>,
}

impl Actions {
    fn handler_of(self, id: ActionId) -> Callback<()> {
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
            ActionId::Watch => watch_label_of(self.is_watching.get()),
        }
    }

    fn glyph_of(self, id: ActionId) -> AnyView {
        match id {
            ActionId::Edit => view! { <PencilIcon /> }.into_any(),
            ActionId::Share => {
                let is_link_copied = self.is_link_copied;
                let swap_key = Signal::derive(move || is_link_copied.get().to_string());
                let icon = move || share_icon_of(is_link_copied.get());
                view! { <Swap swap_key=swap_key>{icon}</Swap> }.into_any()
            }
            ActionId::Watch => {
                let is_watching = self.is_watching;
                let swap_key = Signal::derive(move || is_watching.get().to_string());
                let icon = move || watch_icon_of(is_watching.get());
                view! { <Swap swap_key=swap_key>{icon}</Swap> }.into_any()
            }
        }
    }
}

fn row_button_of(id: ActionId, actions: Actions) -> impl IntoView + use<> {
    let variant = variant_of(id);
    let handler = actions.handler_of(id);
    let run = move |_: MouseEvent| handler.run(());
    let glyph = actions.glyph_of(id);
    let label = move || actions.label_of(id);
    view! {
        <Button r#type="button" variant=variant attr:data-action=id.key() on_click=run>
            {glyph}
            {label}
        </Button>
    }
}

fn folded_item_of(id: ActionId, actions: Actions) -> impl IntoView + use<> {
    let handler = actions.handler_of(id);
    let run = move |_: MouseEvent| handler.run(());
    let glyph = actions.glyph_of(id);
    let label = move || actions.label_of(id);
    view! {
        <DropdownMenuItem on_click=run>
            {glyph}
            {label}
        </DropdownMenuItem>
    }
}

fn archive_item_of(is_archived: bool, on_archive: Callback<()>) -> AnyView {
    let run = move |_: MouseEvent| on_archive.run(());
    if is_archived {
        return view! {
            <DropdownMenuItem on_click=run>
                <ArchiveRestoreIcon />
                "Restore project"
            </DropdownMenuItem>
        }
        .into_any();
    }
    view! {
        <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive on_click=run>
            <ArchiveIcon />
            "Archive project"
        </DropdownMenuItem>
    }
    .into_any()
}

/// Counts again how many actions fit each time the row or the measuring copies change size.
/// Dropping it stops watching.
struct FitWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn(Array)>,
}

impl FitWatch {
    fn start(
        row: Element,
        measure: Element,
        visible_count: RwSignal<usize>,
        is_measured: RwSignal<bool>,
    ) -> Option<Self> {
        let observed_row = row.clone();
        let observed_measure = measure.clone();
        let on_resize = Closure::<dyn Fn(Array)>::new(move |_entries: Array| {
            let budget = row.client_width() - TITLE_MIN_PX - ROW_GAP_PX;
            let count = count_that_fits(&measure, budget);
            visible_count.try_set(count);
            is_measured.try_set(true);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&observed_row);
        observer.observe(&observed_measure);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for FitWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The header's actions: as many as fit beside the title stay in the row, Edit the longest, and
/// the others fold into More, which also archives or restores the project.
#[component]
pub fn HeaderActions(
    /// The row the title shares with the actions: its width decides how many actions stay out.
    row_ref: NodeRef<Div>,
    #[prop(into)] is_watching: Signal<bool>,
    #[prop(into)] is_link_copied: Signal<bool>,
    #[prop(into)] is_archived: Signal<bool>,
    on_edit: Callback<()>,
    on_share: Callback<()>,
    on_watch: Callback<()>,
    on_archive: Callback<()>,
) -> impl IntoView {
    let measure_ref = NodeRef::<Div>::new();
    let visible_count = RwSignal::new(BY_PRIORITY.len());
    let is_measured = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<FitWatch>);
    let actions = Actions {
        is_watching,
        is_link_copied,
        on_edit,
        on_share,
        on_watch,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(row) = row_ref.get() else {
            return;
        };
        let Some(measure) = measure_ref.get() else {
            return;
        };
        let row: Element = row.unchecked_into();
        let measure: Element = measure.unchecked_into();
        let started = FitWatch::start(row, measure, visible_count, is_measured);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    let row_class = move || {
        let unmeasured = unmeasured_of(is_measured.get());
        cn(&[ROW, unmeasured])
    };
    let in_row = move || {
        let count = visible_count.get();
        let shown = ROW_ORDER.iter().filter(move |id| is_in_row(**id, count));
        let buttons = shown.map(move |id| row_button_of(*id, actions));
        buttons.collect_view()
    };
    let folded_items = move || {
        let count = visible_count.get();
        let folded = &BY_PRIORITY[count..];
        let items = folded.iter().map(move |id| folded_item_of(*id, actions));
        items.collect_view()
    };
    let separator = move || {
        let has_folded = visible_count.get() < BY_PRIORITY.len();
        has_folded.then(|| view! { <DropdownMenuSeparator /> })
    };
    let archive_item = move || archive_item_of(is_archived.get(), on_archive);
    let more_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    view! {
        <div class=row_class>
            {in_row}
            <DropdownMenu>
                <DropdownMenuTrigger
                    class=more_class
                    attr:data-action="more"
                    attr:aria-label="More actions"
                >
                    <EllipsisIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-48">
                    {folded_items}
                    {separator}
                    {archive_item}
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
        <div
            aria-hidden="true"
            class="pointer-events-none absolute top-0 left-0 h-0 w-0 overflow-hidden"
        >
            <div node_ref=measure_ref inert=true class="invisible flex w-max gap-2">
                <Button r#type="button" tabindex=UNREACHABLE attr:data-measure="edit">
                    <PencilIcon />
                    "Edit"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    tabindex=UNREACHABLE
                    attr:data-measure="share"
                >
                    <Share2Icon />
                    "Share"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    tabindex=UNREACHABLE
                    attr:data-measure="watch"
                >
                    <EyeIcon />
                    "Watching"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    tabindex=UNREACHABLE
                    attr:data-measure="more"
                    attr:aria-label="More actions"
                >
                    <EllipsisIcon />
                </Button>
            </div>
        </div>
    }
}
