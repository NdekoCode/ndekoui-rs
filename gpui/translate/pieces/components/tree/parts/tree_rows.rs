use ndekoui_gpui::motion::Carry;
use ndekoui_gpui::state::{CopyValue, use_hook};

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
        let frame = cn([frame_class_of(is_clipped), presence.look()]);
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
