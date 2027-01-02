use ndekoui_gpui::motion::{
    LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup,
    use_layout_slide, use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{CopyValue, use_hook};
use ndekoui_gpui::tree::{ItemMeta, TreeInstance, TreeItemElement, TreeItemInstance};

use crate::components::lib::motion_presets::{EASE_IN_OUT_STRONG, row_presence_of, spring_of};
use crate::components::ui::tree::TreeItem;

const TRAVEL: Transition = Transition::tween(0.25, EASE_IN_OUT_STRONG);

#[derive(Clone, Copy, PartialEq)]
enum Tint {
    Missing,
    Gliding,
    Still,
}

#[derive(Clone, Copy, PartialEq)]
struct RowLook {
    motion: PresenceMotion,
    glide: Transition,
    has_guides: bool,
    highlight: Option<TravelGroup>,
    slide: Option<LayoutSlide>,
}

#[derive(Clone, PartialEq)]
struct RowParts {
    label: Callback<TreeItemInstance, AnyElement>,
    leading: Option<Callback<TreeItemInstance, AnyElement>>,
    trailing: Option<Callback<TreeItemInstance, AnyElement>>,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
}

fn id_of(item: &TreeItemInstance) -> String {
    item.id()
}

fn layout_of(items: &[TreeItemInstance]) -> String {
    let ids: Vec<String> = items.iter().map(TreeItemInstance::id).collect();
    ids.join("\n")
}

fn shown_level_of(meta: Option<ItemMeta>, kept_level: CopyValue<usize>) -> usize {
    let Some(meta) = meta else {
        return kept_level.cloned();
    };
    kept_level.set(meta.level);
    meta.level
}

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

fn frame_look_of(is_clipped: bool) -> Look {
    let frame = Look::new().flex().min_w_0().items_center().gap_1p5();
    if is_clipped {
        return frame.overflow_hidden();
    }
    frame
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

pub struct TreeRows {
    key: Key,
    tree: TreeInstance,
    label: Callback<TreeItemInstance, AnyElement>,
    has_guides: bool,
    leading: Option<Callback<TreeItemInstance, AnyElement>>,
    trailing: Option<Callback<TreeItemInstance, AnyElement>>,
    element: Option<Callback<TreeItemInstance, TreeItemElement>>,
    travels: bool,
}

component!(TreeRows);

#[allow(dead_code)]
impl TreeRows {
    #[track_caller]
    pub fn new(
        tree: TreeInstance,
        label: impl Fn(TreeItemInstance) -> AnyElement + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            tree,
            label: Callback::new(label),
            has_guides: false,
            leading: None,
            trailing: None,
            element: None,
            travels: false,
        }
    }

    pub fn has_guides(mut self, has_guides: bool) -> Self {
        self.has_guides = has_guides;
        self
    }

    pub fn leading(mut self, leading: impl Fn(TreeItemInstance) -> AnyElement + 'static) -> Self {
        self.leading = Some(Callback::new(leading));
        self
    }

    pub fn trailing(mut self, trailing: impl Fn(TreeItemInstance) -> AnyElement + 'static) -> Self {
        self.trailing = Some(Callback::new(trailing));
        self
    }

    pub fn element(
        mut self,
        element: impl Fn(TreeItemInstance) -> TreeItemElement + 'static,
    ) -> Self {
        self.element = Some(Callback::new(element));
        self
    }

    pub fn travels(mut self, travels: bool) -> Self {
        self.travels = travels;
        self
    }
}

impl RenderOnce for TreeRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tree,
            label,
            has_guides,
            leading,
            trailing,
            element,
            travels,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = row_presence_of(reduce);
        let glide = spring_of(reduce);
        let group = use_travel_group(window, cx);
        let has_selection = tree.has_selection();
        let highlight = has_selection.then_some(group);
        let layout_slide = use_layout_slide(window, cx);
        let slide = travels.then_some(layout_slide);
        let items = tree.items();
        if travels {
            let layout = layout_of(&items);
            layout_slide.follow(&layout, &TRAVEL, reduce);
        }
        let list = use_presence_list(window, cx, &items, id_of, PresenceMode::Sync);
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

        div()
            .children(
                rows.into_iter().map(|row| {
                    TreeRow::new(row.item, row.presence, look, parts.clone()).key(row.key)
                }),
            )
            .into_any_element()
    }
}

struct GlidingTint {
    key: Key,
    group: TravelGroup,
    transition: Transition,
}

component!(GlidingTint);

impl GlidingTint {
    #[track_caller]
    fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            group,
            transition,
        }
    }
}

impl RenderOnce for GlidingTint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let travel = use_travel(window, cx, self.group, self.transition);
        let look = cn([tint_look(), travel.look()]);
        div().look(look).carried(travel)
    }
}

struct TreeRow {
    key: Key,
    item: TreeItemInstance,
    presence: PresenceRow,
    look: RowLook,
    parts: RowParts,
}

component!(TreeRow);

impl TreeRow {
    #[track_caller]
    pub fn new(
        item: TreeItemInstance,
        presence: PresenceRow,
        look: RowLook,
        parts: RowParts,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            look,
            parts,
        }
    }
}

impl RenderOnce for TreeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            look,
            parts,
            ..
        } = self;
        let presence = use_row_presence(window, cx, presence, look.motion);
        let kept_level = use_hook(window, cx, || CopyValue::new(0));
        let meta = item.meta();
        let has_left = meta.is_none();
        let level = shown_level_of(meta, kept_level);
        let is_resizing = presence.share() < 1.0;
        let is_clipped = is_resizing || has_left;
        let frame = cn([frame_look_of(is_clipped), presence.look()]);
        let mut guides = 0;
        if look.has_guides {
            guides = level;
        }
        let tint = tint_of(&item, look.highlight);
        let gliding = look.highlight.filter(|_| tint == Tint::Gliding);
        let gliding = gliding.map(|group| GlidingTint::new(group, look.glide));
        let still = (tint == Tint::Still).then(|| div().look(tint_look()));
        let key = item.id();
        let element = element_of(parts.element, &item);
        let leading = parts.leading.map(|leading| leading.call(item.clone()));
        let trailing = parts.trailing.map(|trailing| trailing.call(item.clone()));
        let content = parts.label.call(item.clone());
        let row_look = Look::new()
            .relative()
            .min_w_0()
            .flex_1()
            .pb_0p5()
            .var("tree-label-tint", gpui::transparent_black());
        let row = TreeItem::new()
            .item(item)
            .element(element)
            .look(row_look)
            .children((1..=guides).map(guide))
            .children(gliding)
            .children(still)
            .child(content);
        let line = div()
            .look(frame)
            .children(leading)
            .child(row)
            .children(trailing)
            .carried(presence);
        match look.slide {
            Some(slide) => line.carried(slide.item(key)).into_any_element(),
            None => line.into_any_element(),
        }
    }
}

const TREE_INDENT: f32 = 20.0;

/// The tint of the selected row, from its indent to its end.
fn tint_look() -> Look {
    let tint = theme().primary.opacity(0.08);
    Look::new()
        .absolute()
        .top_0()
        .right_0()
        .bottom(px(2.0))
        .rounded(theme().radius_md)
        .bg(tint)
        .using(|look, vars| look.left(vars.px("tree-padding")))
}

/// The line at the end of one step of the indent.
fn guide(step: usize) -> impl IntoElement {
    let line = Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .w(theme().hairline)
        .bg(theme().border)
        .using(move |look, vars| {
            let indent = vars.px_or("tree-indent", px(TREE_INDENT));
            let end = indent * step as f32;
            look.left(end - theme().hairline - px(4.0))
        });
    div().look(line)
}
