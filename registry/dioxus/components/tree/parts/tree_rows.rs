use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::tree::{ItemMeta, TreeInstance, TreeItemInstance};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::tree::TreeItem;

const FRAME: &str = "flex min-w-0 items-center gap-1.5";

const CLIPPED: &str = "overflow-hidden";

const ITEM: &str = "relative min-w-0 flex-1 ps-(--row-indent) pb-0.5";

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

fn id_of(item: &TreeItemInstance) -> String {
    item.id()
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

/// The rows of `tree`, each drawn with `label`. Rows that are there when
/// the tree mounts do not animate: only the ones a folder opens or closes
/// later arrive and leave with their height and opacity.
#[component]
pub fn TreeRows(
    tree: TreeInstance,
    label: Callback<TreeItemInstance, Element>,
    #[props(default)] has_guides: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let items = tree.items();
    let list = use_presence_list(&items, id_of, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        for row in rows {
            TreeRow {
                key: "{row.key}",
                item: row.item,
                presence: row.presence,
                motion,
                has_guides,
                label,
            }
        }
    }
}

/// One row: its frame indented by its level, around the tree's item. The
/// frame clips the row while its height moves or once it has left.
#[component]
fn TreeRow(
    item: TreeItemInstance,
    presence: PresenceRow,
    motion: PresenceMotion,
    has_guides: bool,
    label: Callback<TreeItemInstance, Element>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let kept_level = use_hook(|| CopyValue::new(0));
    let meta = item.meta();
    let has_left = meta.is_none();
    let level = shown_level_of(meta, kept_level);
    let look = presence.style();
    let frame_style = frame_style_of(level, &look);
    let is_resizing = is_moving(&look);
    let is_clipped = is_resizing || has_left;
    let frame_class = frame_class_of(is_clipped);
    let item_class = item_class_of(has_guides);
    let content = label.call(item.clone());

    rsx! {
        div {
            "data-slot": "tree-row",
            style: frame_style,
            class: frame_class,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            TreeItem { item, class: item_class, {content} }
        }
    }
}
