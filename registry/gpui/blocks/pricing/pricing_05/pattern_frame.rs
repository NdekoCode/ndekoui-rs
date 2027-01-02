use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::paint::{self, Picture};
use ndekoui_gpui::prelude::*;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.02))
        .relative()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .p_5()
        .at_container(px(448.0), |look| look.p_10())
}

/// One zigzag, that repeats over the frame.
const TILE: &str = r##"<pattern id="zigzag" width="16" height="10" patternUnits="userSpaceOnUse"><path d="M0 7.5 4 2.5 8 7.5 12 2.5 16 7.5" fill="none" stroke="INK" stroke-opacity="CLARITY" stroke-linejoin="round" stroke-width="HAIRLINE"/></pattern>"##;

const TILE_WIDTH: f32 = 16.0;

/// The time the pattern takes to move by one tile.
const DRIFT_MS: f64 = 3200.0;

const SEEN_SHARE: f64 = 0.2;

/// Drawn once: only its place changes while it drifts.
fn zigzags() -> Picture {
    paint::picture(|size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let border = theme().border;
        let hairline = f32::from(theme().hairline);
        let tile = TILE
            .replace("INK", &paint::hex(border))
            .replace("CLARITY", &border.a.to_string())
            .replace("HAIRLINE", &hairline.to_string());
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><defs>{tile}</defs><rect width="100%" height="100%" fill="url(#zigzag)"/></svg>"##
        )
    })
}

struct Drift {
    key: Key,
    is_drifting: bool,
}

component!(Drift);

impl Drift {
    #[track_caller]
    fn new(is_drifting: bool) -> Self {
        Self {
            key: Key::here(),
            is_drifting,
        }
    }
}

impl RenderOnce for Drift {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let time = use_running_time(window, cx, self.is_drifting);
        let share = (time / DRIFT_MS).fract() as f32;
        let left = px(TILE_WIDTH * (share - 1.0));
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(left)
            .right(px(-TILE_WIDTH) - left)
            .child(zigzags())
    }
}

pub struct PatternFrame {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(PatternFrame);
ndekoui_gpui::default_new!(PatternFrame);

#[allow(dead_code)]
impl PatternFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for PatternFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PatternFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let options = InViewOptions {
            amount: SEEN_SHARE,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let is_still = use_prefers_reduced_motion(window, cx)();
        let is_drifting = view.is_in_view() && !is_still;
        let caller = look.unwrap_or_default();
        let looks = cn([frame_look(), caller]);
        div()
            .look(looks)
            .child(Drift::new(is_drifting))
            .children(children)
            .carried(view)
    }
}
