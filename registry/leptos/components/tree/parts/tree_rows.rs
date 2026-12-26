use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    BothNodes, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup,
    use_layout_slide, use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::tree::{ItemMeta, TreeInstance, TreeItemElement, TreeItemInstance};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{EASE_IN_OUT_STRONG, row_presence_of, spring_of};
use crate::components::ui::tree::TreeItem;

const FRAME: &str = "flex min-w-0 items-center gap-1.5";

const CLIPPED: &str = "overflow-hidden";

const ITEM: &str = "relative min-w-0 flex-1 ps-(--row-indent) pb-0.5";

const HIGHLIGHT: &str = "bg-primary/[0.08] pointer-events-none absolute start-(--row-indent) end-0 top-0 bottom-0.5 -z-10 rounded-md";

const LABEL_WITHOUT_TINT: &str = "[&[data-selected=true]:not([data-search-match=true])_[data-slot=tree-item-label]]:bg-transparent";

const GUIDES: &str = concat!(
    "bg-no-repeat [background-position:-0.25rem_0] [background-size:var(--row-indent)_100%] ",
    "bg-[repeating-linear-gradient(to_right,transparent_0_calc(var(--tree-indent)_-_var(--hairline)),var(--border)_calc(var(--tree-indent)_-_var(--hairline))_var(--tree-indent))]",
);

const MOVING: &str = "transition:";

const TRAVEL: Transition = Transition::tween(0.25, EASE_IN_OUT_STRONG);

#[derive(Clone)]
struct ListedRow(TreeItemInstance);

impl PartialEq for ListedRow {
    fn eq(&self, other: &Self) -> bool {
        self.0.id() == other.0.id()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tint {
    Missing,
    Gliding,
    Still,
}

#[derive(Clone, Copy)]
struct RowLook {
    motion: Signal<PresenceMotion>,
    glide: Signal<Transition>,
    has_guides: bool,
    highlight: Option<TravelGroup>,
    slide: Option<LayoutSlide>,
}

#[derive(Clone, Copy)]
struct RowParts {
    label: Callback<TreeItemInstance, AnyView>,
    leading: Option<Callback<TreeItemInstance, AnyView>>,
    trailing: Option<Callback<TreeItemInstance, AnyView>>,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
}

#[derive(Clone)]
struct RowItemParts {
    item: TreeItemInstance,
    class: String,
    label: Callback<TreeItemInstance, AnyView>,
    highlight: Option<TravelGroup>,
    glide: Signal<Transition>,
}

fn listed_rows_of(tree: TreeInstance) -> Vec<ListedRow> {
    let items = tree.items();
    items.into_iter().map(ListedRow).collect()
}

fn id_of(row: &ListedRow) -> String {
    row.0.id()
}

fn shown_rows_of(
    items: Signal<Vec<ListedRow>>,
    slide: Option<LayoutSlide>,
    should_reduce_motion: Signal<bool>,
) -> Signal<Vec<ListedRow>> {
    let Some(slide) = slide else {
        return items;
    };
    let drawn = RwSignal::new(items.get_untracked());
    Effect::new(move |_| {
        let next = items.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(TRAVEL, reduce);
        drawn.set(next);
    });
    drawn.into()
}

fn shown_level_of(meta: Option<ItemMeta>, kept_level: StoredValue<usize>) -> usize {
    let Some(meta) = meta else {
        return kept_level.get_value();
    };
    kept_level.set_value(meta.level);
    meta.level
}

fn frame_style_of(level: usize, look: &str) -> String {
    format!("--row-indent:calc(var(--tree-indent) * {level});{look}")
}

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

fn tint_of(item: &TreeItemInstance) -> Tint {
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

fn tint_mark_of(tint: Tint, group: TravelGroup, glide: Signal<Transition>) -> AnyView {
    match tint {
        Tint::Gliding => view! { <GlidingTint group=group transition=glide /> }.into_any(),
        Tint::Still => view! { <span aria-hidden="true" class=HIGHLIGHT></span> }.into_any(),
        Tint::Missing => ().into_any(),
    }
}

fn tint_view_of(item: TreeItemInstance, group: TravelGroup, glide: Signal<Transition>) -> AnyView {
    let tint = Memo::new(move |_| tint_of(&item));
    let view = move || tint_mark_of(tint.get(), group, glide);
    view.into_any()
}

fn row_item_view(parts: RowItemParts, element: TreeItemElement) -> AnyView {
    let RowItemParts {
        item,
        class,
        label,
        highlight,
        glide,
    } = parts;
    let label_item = item.clone();
    let Some(group) = highlight else {
        return view! {
            <TreeItem item=item element=element class=class>
                {label.run(label_item)}
            </TreeItem>
        }
        .into_any();
    };
    let tint_item = item.clone();
    view! {
        <TreeItem item=item element=element class=class>
            {tint_view_of(tint_item, group, glide)}
            {label.run(label_item)}
        </TreeItem>
    }
    .into_any()
}

fn row_content_of(
    leading: Option<AnyView>,
    item_view: AnyView,
    trailing: Option<AnyView>,
) -> AnyView {
    let has_sides = leading.is_some() || trailing.is_some();
    if !has_sides {
        return item_view;
    }
    (leading, item_view, trailing).into_any()
}

fn item_view_of(
    parts: RowItemParts,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
) -> AnyView {
    let Some(element) = element else {
        return row_item_view(parts, TreeItemElement::Button);
    };
    let element_item = parts.item.clone();
    let chosen = Memo::new(move |_| element.run(element_item.clone()));
    let view = move || row_item_view(parts.clone(), chosen.get());
    view.into_any()
}

#[component]
pub fn TreeRows(
    tree: TreeInstance,
    #[prop(into)] label: Callback<TreeItemInstance, AnyView>,
    #[prop(optional)] has_guides: bool,
    #[prop(optional, into)] leading: Option<Callback<TreeItemInstance, AnyView>>,
    #[prop(optional, into)] trailing: Option<Callback<TreeItemInstance, AnyView>>,
    #[prop(optional, into)] element: Option<Callback<TreeItemInstance, TreeItemElement>>,
    #[prop(optional)] travels: bool,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let glide = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let group = use_travel_group();
    let has_selection = tree.has_selection();
    let highlight = has_selection.then_some(group);
    let slide = travels.then(use_layout_slide);
    let items = Signal::derive(move || listed_rows_of(tree));
    let shown = shown_rows_of(items, slide, should_reduce_motion);
    let list = use_presence_list(shown, id_of, PresenceMode::Sync);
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

    view! {
        <For each=move || list.rows() key=|row| row.key.clone() let:row>
            <TreeRow item=row.item.0 presence=row.presence look=look parts=parts />
        </For>
    }
}

#[component]
fn GlidingTint(group: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(group, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=HIGHLIGHT></span> }
}

#[component]
fn TreeRow(
    item: TreeItemInstance,
    presence: PresenceRow,
    look: RowLook,
    parts: RowParts,
) -> impl IntoView {
    let presence = use_row_presence(presence, look.motion);
    let kept_level = StoredValue::new(0);
    let style_item = item.clone();
    let frame_style = move || {
        let meta = style_item.meta();
        let level = shown_level_of(meta, kept_level);
        let look = presence.style();
        frame_style_of(level, &look)
    };
    let class_item = item.clone();
    let frame_class = move || {
        let look = presence.style();
        let is_resizing = is_moving(&look);
        let has_left = class_item.meta().is_none();
        let is_clipped = is_resizing || has_left;
        frame_class_of(is_clipped)
    };
    let leading_view = parts.leading.map(|leading| leading.run(item.clone()));
    let trailing_view = parts.trailing.map(|trailing| trailing.run(item.clone()));
    let item_parts = RowItemParts {
        item,
        class: item_class_of(look.has_guides),
        label: parts.label,
        highlight: look.highlight,
        glide: look.glide,
    };
    let item_view = item_view_of(item_parts, parts.element);
    let content = row_content_of(leading_view, item_view, trailing_view);
    if let Some(slide) = look.slide {
        let nodes = BothNodes(presence.node(), slide.item());
        return view! {
            <div data-slot="tree-row" style=frame_style class=frame_class node_ref=nodes>
                {content}
            </div>
        }
        .into_any();
    }

    view! {
        <div data-slot="tree-row" style=frame_style class=frame_class node_ref=presence.node()>
            {content}
        </div>
    }
    .into_any()
}
