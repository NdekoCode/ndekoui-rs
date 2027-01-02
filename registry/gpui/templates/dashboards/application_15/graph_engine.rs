use std::collections::HashMap;

use gpui::{Bounds, PathBuilder, Pixels, Point, canvas, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use super::data::{GRAPH_LINKS, GRAPH_NODES, GraphLink, NodeKind};
use super::graph_layouts::{Guide, LAYOUT_IDS, LayoutId, Place, StageBox, arrangement_of};

const GLIDE_MS: f64 = 900.0;

const ACCOUNT_STAGGER_MS: f64 = 18.0;

const CONTACT_LAG_MS: f64 = 90.0;

const CONTACT_STAGGER_MS: f64 = 14.0;

const GUIDE_FADE_MS: f64 = 450.0;

/// Under this level a guide is not drawn.
const GUIDE_REST: f64 = 0.01;

const GUIDE_ALPHA: f32 = 0.1;

type Places = HashMap<&'static str, Place>;

type Levels = [f64; LAYOUT_IDS.len()];

fn ease_in_out(progress: f64) -> f64 {
    if progress < 0.5 {
        return 4.0 * progress.powi(3);
    }
    let mirrored = -2.0 * progress + 2.0;
    1.0 - mirrored.powi(3) / 2.0
}

fn levels_of(layout: LayoutId) -> Levels {
    LAYOUT_IDS.map(|id| {
        let is_shown = id == layout;
        f64::from(u8::from(is_shown))
    })
}

/// When each node leaves: the accounts first, then the people.
fn delays_of() -> impl Iterator<Item = (&'static str, f64)> {
    let mut accounts = 0.0;
    let mut contacts = 0.0;
    GRAPH_NODES.iter().map(move |node| {
        let delay = match node.kind {
            NodeKind::Account => {
                let delay = accounts * ACCOUNT_STAGGER_MS;
                accounts += 1.0;
                delay
            }
            NodeKind::Contact => {
                let delay = CONTACT_LAG_MS + contacts * CONTACT_STAGGER_MS;
                contacts += 1.0;
                delay
            }
        };
        (node.id, delay)
    })
}

fn between(from: Place, to: Place, share: f64) -> Place {
    Place {
        x: from.x + (to.x - from.x) * share,
        y: from.y + (to.y - from.y) * share,
    }
}

struct Motion {
    layout: LayoutId,
    stage: Option<StageBox>,
    from: Places,
    places: Places,
    levels: Levels,
    /// None at rest.
    started_at: Option<f64>,
    ticked_at: f64,
}

impl Motion {
    fn new(layout: LayoutId) -> Self {
        Self {
            layout,
            stage: None,
            from: Places::new(),
            places: Places::new(),
            levels: levels_of(layout),
            started_at: None,
            ticked_at: 0.0,
        }
    }

    fn settle(&mut self, plan: GraphPlan, goal: Places) {
        self.layout = plan.layout;
        self.stage = Some(plan.stage);
        self.places = goal;
        self.levels = levels_of(plan.layout);
        self.started_at = None;
    }

    fn leave_for(&mut self, layout: LayoutId, now: f64) {
        self.layout = layout;
        self.from = self.places.clone();
        self.started_at = Some(now);
        self.ticked_at = now;
    }

    fn move_nodes(&mut self, goal: &Places, elapsed: f64) -> bool {
        let mut is_moving = false;
        for (id, delay) in delays_of() {
            let ends = self.from.get(id).zip(goal.get(id));
            let Some((from, to)) = ends else {
                continue;
            };
            let raw = (elapsed - delay) / GLIDE_MS;
            let progress = raw.clamp(0.0, 1.0);
            let place = between(*from, *to, ease_in_out(progress));
            self.places.insert(id, place);
            is_moving |= progress < 1.0;
        }
        is_moving
    }

    fn fade_guides(&mut self, since_last: f64) -> bool {
        let step = since_last / GUIDE_FADE_MS;
        let goals = levels_of(self.layout);
        let mut is_fading = false;
        for (level, goal) in self.levels.iter_mut().zip(goals) {
            let gap = goal - *level;
            *level += gap.clamp(-step, step);
            let remaining = (goal - *level).abs();
            if remaining <= GUIDE_REST {
                *level = goal;
                continue;
            }
            is_fading = true;
        }
        is_fading
    }

    fn advance(&mut self, goal: &Places, now: f64) {
        let Some(started_at) = self.started_at else {
            return;
        };
        let since_last = now - self.ticked_at;
        self.ticked_at = now;
        let is_moving = self.move_nodes(goal, now - started_at);
        let is_fading = self.fade_guides(since_last.max(0.0));
        let is_at_rest = !is_moving && !is_fading;
        if is_at_rest {
            self.started_at = None;
        }
    }

    fn guides(&self, stage: StageBox) -> Vec<FadedGuide> {
        let mut shown = Vec::new();
        for (layout, level) in LAYOUT_IDS.into_iter().zip(self.levels) {
            if level < GUIDE_REST {
                continue;
            }
            let arrangement = arrangement_of(layout, stage);
            let faded = arrangement.guides.into_iter().map(|guide| FadedGuide {
                guide,
                level: level as f32,
            });
            shown.extend(faded);
        }
        shown
    }
}

#[derive(Clone, Copy)]
pub struct GraphPlan {
    pub layout: LayoutId,
    pub stage: StageBox,
    /// False puts every node in its place at once.
    pub is_live: bool,
}

struct FadedGuide {
    guide: Guide,
    level: f32,
}

/// Where the map stands on this frame.
pub struct GraphView {
    pub places: Places,
    guides: Vec<FadedGuide>,
}

/// Glides the nodes from one layout to the next. Nothing is drawn before the stage has a size.
#[track_caller]
pub fn use_graph_motion(
    window: &mut Window,
    cx: &mut App,
    layout: LayoutId,
    plan: Option<GraphPlan>,
) -> Option<GraphView> {
    let kept = use_hook(window, cx, || CopyValue::new(Motion::new(layout)));
    let plan = plan?;
    let now = now_ms();
    let goal = arrangement_of(plan.layout, plan.stage).places;
    let mut motion = kept.write();
    let is_resized = motion.stage != Some(plan.stage);
    let is_still = is_resized || !plan.is_live;
    let has_new_layout = motion.layout != plan.layout;
    if is_still {
        motion.settle(plan, goal);
    } else {
        if has_new_layout {
            motion.leave_for(plan.layout, now);
        }
        motion.advance(&goal, now);
    }
    if motion.started_at.is_some() {
        window.request_animation_frame();
    }
    let view = GraphView {
        places: motion.places.clone(),
        guides: motion.guides(plan.stage),
    };
    Some(view)
}

#[derive(Clone, Copy)]
struct Pen {
    color: Hsla,
    width: f32,
}

fn stroke(window: &mut Window, pen: Pen, trace: impl FnOnce(&mut PathBuilder)) {
    let mut builder = PathBuilder::stroke(px(pen.width));
    trace(&mut builder);
    if let Ok(path) = builder.build() {
        window.paint_path(path, pen.color);
    }
}

fn spot_in(bounds: Bounds<Pixels>, x: f64, y: f64) -> Point<Pixels> {
    bounds.origin + point(px(x as f32), px(y as f32))
}

fn trace_guide(builder: &mut PathBuilder, bounds: Bounds<Pixels>, guide: Guide) {
    match guide {
        Guide::Ellipse { x, y, rx, ry } => {
            let radii = point(px(rx as f32), px(ry as f32));
            let start = spot_in(bounds, x - rx, y);
            let across = spot_in(bounds, x + rx, y);
            builder.move_to(start);
            builder.arc_to(radii, px(0.0), false, true, across);
            builder.arc_to(radii, px(0.0), false, true, start);
        }
        Guide::Line { x1, y1, x2, y2 } => {
            builder.move_to(spot_in(bounds, x1, y1));
            builder.line_to(spot_in(bounds, x2, y2));
        }
    }
}

/// A line between two places of the stage.
type Segment = (Place, Place);

fn is_link_of(link: &GraphLink, id: Option<&str>) -> bool {
    let Some(id) = id else {
        return false;
    };
    let is_account = link.account_id == id;
    let is_contact = link.contact_id == id;
    is_account || is_contact
}

fn segments_of(places: &Places, is_drawn: impl Fn(&GraphLink) -> bool) -> Vec<Segment> {
    let mut segments = Vec::new();
    for link in GRAPH_LINKS.iter().filter(|link| is_drawn(link)) {
        let account = places.get(link.account_id);
        let contact = places.get(link.contact_id);
        segments.extend(account.copied().zip(contact.copied()));
    }
    segments
}

/// The guides of the layout, then the links: quiet ones, the previewed ones, the selected ones.
pub fn graph_lines(
    view: GraphView,
    selected_id: Option<&'static str>,
    preview_id: Option<&'static str>,
) -> impl IntoElement {
    let ink = theme().foreground;
    let accent = theme().primary;
    let quiet = segments_of(&view.places, |link| !is_link_of(link, selected_id));
    let previewed = segments_of(&view.places, |link| is_link_of(link, preview_id));
    let selected = segments_of(&view.places, |link| is_link_of(link, selected_id));
    let quiet_pen = Pen {
        color: ink.opacity(0.22),
        width: 1.1,
    };
    let preview_pen = Pen {
        color: accent.opacity(0.5),
        width: 1.5,
    };
    let selected_pen = Pen {
        color: accent.opacity(0.9),
        width: 1.8,
    };
    let layers = [
        (quiet_pen, quiet),
        (preview_pen, previewed),
        (selected_pen, selected),
    ];
    let guides = view.guides;
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        for faded in &guides {
            let pen = Pen {
                color: ink.opacity(faded.level * GUIDE_ALPHA),
                width: 1.0,
            };
            stroke(window, pen, |builder| {
                trace_guide(builder, bounds, faded.guide);
            });
        }
        for (pen, segments) in &layers {
            stroke(window, *pen, |builder| {
                for (from, to) in segments {
                    builder.move_to(spot_in(bounds, from.x, from.y));
                    builder.line_to(spot_in(bounds, to.x, to.y));
                }
            });
        }
    };
    canvas(|_, _, _| (), paint).absolute().inset_0().size_full()
}
