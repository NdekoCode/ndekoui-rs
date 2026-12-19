use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup,
    use_layout_slide, use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::tree::{ItemMeta, TreeInstance, TreeItemElement, TreeItemInstance};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{EASE_IN_OUT_STRONG, row_presence_of, spring_of};
use crate::components::ui::tree::TreeItem;

const FRAME: &str = "flex min-w-0 items-center gap-1.5";

const CLIPPED: &str = "overflow-hidden";

const ITEM: &str = "relative min-w-0 flex-1 ps-(--row-indent) pb-0.5";

const HIGHLIGHT: &str = "bg-primary/[0.08] pointer-events-none absolute start-(--row-indent) end-0 top-0 bottom-0.5 -z-10 rounded-md";

/// The highlight glides between rows, so the label stops drawing its own
/// tint on a selected row. A search match keeps its colour.
const LABEL_WITHOUT_TINT: &str = "[&[data-selected=true]:not([data-search-match=true])_[data-slot=tree-item-label]]:bg-transparent";

/// One hairline per level of nesting, each under the icon of the folder it
/// belongs to.
const GUIDES: &str = concat!(
    "bg-no-repeat [background-position:-0.25rem_0] [background-size:var(--row-indent)_100%] ",
    "bg-[repeating-linear-gradient(to_right,transparent_0_calc(var(--tree-indent)_-_var(--hairline)),var(--border)_calc(var(--tree-indent)_-_var(--hairline))_var(--tree-indent))]",
);

/// The text a moving look holds: the presence writes a transition only
/// while the row enters or leaves.
const MOVING: &str = "transition:";

/// How a row travels to its new place when the rows change order.
const TRAVEL: Transition = Transition::tween(0.25, EASE_IN_OUT_STRONG);

/// The tint a selected row draws under its label.
#[derive(Clone, Copy, PartialEq)]
enum Tint {
    /// The row is not selected.
    Missing,
    /// The only selected row, still in the tree: the highlight glides to
    /// it from the row selected before.
    Gliding,
    /// One of several selected rows, or a row on its way out: a plain
    /// tint, so its removal never waits for the highlight to land.
    Still,
}

/// How every row of a tree looks and moves.
#[derive(Clone, Copy, PartialEq)]
struct RowLook {
    motion: PresenceMotion,
    glide: Transition,
    has_guides: bool,
    highlight: Option<TravelGroup>,
    slide: Option<LayoutSlide>,
}

/// What every row of a tree draws.
#[derive(Clone, Copy, PartialEq)]
struct RowParts {
    label: Callback<TreeItemInstance, Element>,
    leading: Option<Callback<TreeItemInstance, Element>>,
    trailing: Option<Callback<TreeItemInstance, Element>>,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
}

fn id_of(item: &TreeItemInstance) -> String {
    item.id()
}

/// The order of the rows, which a slide follows.
fn layout_of(items: &[TreeItemInstance]) -> String {
    let ids: Vec<String> = items.iter().map(TreeItemInstance::id).collect();
    ids.join("\n")
}

/// A row that left the visible tree has no place while it fades out: it
/// keeps the level it had.
fn shown_level_of(meta: Option<ItemMeta>, mut kept_level: CopyValue<usize>) -> usize {
    let Some(meta) = meta else {
        return kept_level.cloned();
    };
    kept_level.set(meta.level);
    meta.level
}

fn frame_style_of(level: usize, look: &str) -> String {
    format!("--row-indent:calc(var(--tree-indent) * {level});{look}")
}

/// Whether the row's height or opacity is moving, as motion's
/// `onAnimationStart` and `onAnimationComplete` bracket it.
fn is_moving(look: &str) -> bool {
    look.contains(MOVING)
}

fn frame_class_of(is_clipped: bool) -> String {
    if is_clipped {
        return cn(&[FRAME, CLIPPED]);
    }
    cn(&[FRAME])
}

fn item_class_of(has_guides: bool) -> String {
    if has_guides {
        return cn(&[ITEM, LABEL_WITHOUT_TINT, GUIDES]);
    }
    cn(&[ITEM, LABEL_WITHOUT_TINT])
}

/// The tint of a selected row, in a tree that selects: one without the
/// selection feature keeps no selected rows.
fn tint_of(item: &TreeItemInstance, highlight: Option<TravelGroup>) -> Tint {
    if highlight.is_none() {
        return Tint::Missing;
    }
    let state = item.tree().state();
    let selected = state.selected_items;
    let item_id = item.id();
    let is_selected = selected.contains(&item_id);
    if !is_selected {
        return Tint::Missing;
    }
    let is_only_selected = selected.len() == 1;
    let is_present = item.meta().is_some();
    let glides = is_only_selected && is_present;
    if glides {
        return Tint::Gliding;
    }
    Tint::Still
}

fn element_of(
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
    item: &TreeItemInstance,
) -> TreeItemElement {
    let Some(element) = element else {
        return TreeItemElement::Button;
    };
    element.call(item.clone())
}

/// The rows of `tree`, each drawn with `label`, `leading` before it and
/// `trailing` after it. Rows that are there when the tree mounts do not
/// animate: only the ones a folder opens or closes later arrive and leave
/// with their height and opacity. In a tree that selects, a highlight
/// glides to the row selected alone. With `travels`, a row slides to its
/// new place when the rows change order. `element` picks each row's
/// element in place of a `<button>`.
#[component]
pub fn TreeRows(
    tree: TreeInstance,
    label: Callback<TreeItemInstance, Element>,
    #[props(default)] has_guides: bool,
    leading: Option<Callback<TreeItemInstance, Element>>,
    trailing: Option<Callback<TreeItemInstance, Element>>,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
    #[props(default)] travels: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = row_presence_of(reduce);
    let glide = spring_of(reduce);
    let group = use_travel_group();
    let has_selection = tree.has_selection();
    let highlight = has_selection.then_some(group);
    let layout_slide = use_layout_slide();
    let slide = travels.then_some(layout_slide);
    let items = tree.items();
    if travels {
        let layout = layout_of(&items);
        // Measures the rows before the list below changes the page.
        layout_slide.follow(&layout, &TRAVEL, reduce);
    }
    let list = use_presence_list(&items, id_of, PresenceMode::Sync);
    let rows = list.rows();
    let look = RowLook {
        motion,
        glide,
        has_guides,
        highlight,
        slide,
    };
    let parts = RowParts {
        label,
        leading,
        trailing,
        element,
    };

    rsx! {
        for row in rows {
            TreeRow {
                key: "{row.key}",
                item: row.item,
                presence: row.presence,
                look,
                parts,
            }
        }
    }
}

/// A highlight that glides to its row from the row selected before, as a
/// `layoutId` does.
#[component]
fn GlidingTint(group: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(group, transition);
    rsx! {
        span {
            aria_hidden: "true",
            class: HIGHLIGHT,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// One row: its frame indented by its level, around the tree's item. The
/// frame clips the row while its height moves or once it has left.
#[component]
fn TreeRow(
    item: TreeItemInstance,
    presence: PresenceRow,
    look: RowLook,
    parts: RowParts,
) -> Element {
    let presence = use_row_presence(presence, look.motion);
    let kept_level = use_hook(|| CopyValue::new(0));
    let meta = item.meta();
    let has_left = meta.is_none();
    let level = shown_level_of(meta, kept_level);
    let presence_look = presence.style();
    let frame_style = frame_style_of(level, &presence_look);
    let is_resizing = is_moving(&presence_look);
    let is_clipped = is_resizing || has_left;
    let frame_class = frame_class_of(is_clipped);
    let item_class = item_class_of(look.has_guides);
    let element = element_of(parts.element, &item);
    let tint = tint_of(&item, look.highlight);
    let has_gliding_tint = tint == Tint::Gliding;
    let has_still_tint = tint == Tint::Still;
    let leading = parts.leading.map(|leading| leading.call(item.clone()));
    let trailing = parts.trailing.map(|trailing| trailing.call(item.clone()));
    let content = parts.label.call(item.clone());
    let slide_mark = look.slide.and_then(|slide| slide.mark());

    rsx! {
        div {
            "data-slot": "tree-row",
            style: frame_style,
            class: frame_class,
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-slide-item": slide_mark,
            onmounted: move |event: MountedEvent| {
                presence.on_mounted(event.clone());
                if let Some(slide) = look.slide {
                    slide.on_mounted(event);
                }
            },
            {leading}
            TreeItem { item, element, class: item_class,
                if has_gliding_tint {
                    if let Some(group) = look.highlight {
                        GlidingTint { group, transition: look.glide }
                    }
                }
                if has_still_tint {
                    span { aria_hidden: "true", class: HIGHLIGHT }
                }
                {content}
            }
            {trailing}
        }
    }
}
