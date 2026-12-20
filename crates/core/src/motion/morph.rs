use super::transition::{CubicBezier, MILLISECONDS_PER_SECOND, Transition};
use super::travel::PageBox;
use super::value::Glide;
use crate::js::js_number;

const COURSE_SPAN: f64 = 1000.0;
const FRAMES_PER_SECOND: f64 = 60.0;
const MAX_MILLISECONDS: f64 = 20_000.0;
const FADE_IN_END: f64 = 0.5;
const FADE_OUT_START: f64 = 0.5;
const FADE_OUT_END: f64 = 0.95;
const HALF: f64 = 0.5;
const PERCENT: f64 = 100.0;

pub const MORPH_TRANSITION: Transition =
    Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

#[derive(Clone, Debug, PartialEq)]
pub struct MorphCourse {
    pub milliseconds: f64,
    pub progress: Vec<f64>,
}

pub fn morph_course(transition: &Transition) -> MorphCourse {
    let glide = Glide::new(transition, 0.0, COURSE_SPAN, 0.0);
    let milliseconds = glide.duration().min(MAX_MILLISECONDS);
    let mut progress = Vec::new();
    let has_duration = milliseconds > 0.0;
    if !has_duration {
        return MorphCourse {
            milliseconds: 0.0,
            progress,
        };
    }
    let seconds = milliseconds / MILLISECONDS_PER_SECOND;
    let frames = seconds * FRAMES_PER_SECOND;
    let last = frames.ceil() as u32;
    let step = milliseconds / f64::from(last);
    for frame in 0..last {
        let time = step * f64::from(frame);
        let sample = glide.sample(time);
        progress.push(sample.value / COURSE_SPAN);
    }
    progress.push(1.0);
    MorphCourse {
        milliseconds,
        progress,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MorphPath {
    Between { from: PageBox, to: PageBox },
    Beside,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MorphFade {
    Still,
    In,
    Out { from: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphShadow {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
    pub color: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphPart {
    pub layout: PageBox,
    pub path: MorphPath,
    pub parent: Option<usize>,
    pub fade: MorphFade,
    pub radius: Option<(f64, f64)>,
    pub shadow: Option<MorphShadow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphFrame {
    pub transform: String,
    pub opacity: Option<f64>,
    pub border_radius: Option<String>,
    pub box_shadow: Option<String>,
}

pub fn morph_frames(parts: &[MorphPart], progress: &[f64]) -> Vec<Vec<MorphFrame>> {
    let mut frames = vec![Vec::with_capacity(progress.len()); parts.len()];
    for point in progress {
        let mut targets: Vec<PageBox> = Vec::with_capacity(parts.len());
        for (index, part) in parts.iter().enumerate() {
            let around = around_of(part, parts, &targets);
            let target = target_of(part, around, *point);
            let frame = frame_of(part, around, target, *point);
            frames[index].push(frame);
            targets.push(target);
        }
    }
    frames
}

#[derive(Clone, Copy)]
struct Around {
    layout: PageBox,
    target: PageBox,
}

fn around_of(part: &MorphPart, parts: &[MorphPart], targets: &[PageBox]) -> Option<Around> {
    let index = part.parent?;
    let parent = parts.get(index)?;
    let target = targets.get(index)?;
    Some(Around {
        layout: parent.layout,
        target: *target,
    })
}

fn target_of(part: &MorphPart, around: Option<Around>, progress: f64) -> PageBox {
    match part.path {
        MorphPath::Between { from, to } => mixed_box(from, to, progress),
        MorphPath::Beside => beside(part.layout, around),
    }
}

fn beside(layout: PageBox, around: Option<Around>) -> PageBox {
    let Some(around) = around else {
        return layout;
    };
    let offset_left = layout.left - around.layout.left;
    let offset_top = layout.top - around.layout.top;
    PageBox {
        left: around.target.left + offset_left,
        top: around.target.top + offset_top,
        ..layout
    }
}

fn mixed_box(from: PageBox, to: PageBox, progress: f64) -> PageBox {
    let from_right = from.left + from.width;
    let from_bottom = from.top + from.height;
    let to_right = to.left + to.width;
    let to_bottom = to.top + to.height;
    let left = mixed(from.left, to.left, progress);
    let top = mixed(from.top, to.top, progress);
    let right = mixed(from_right, to_right, progress);
    let bottom = mixed(from_bottom, to_bottom, progress);
    PageBox {
        left,
        top,
        width: right - left,
        height: bottom - top,
    }
}

fn mixed(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    from + span * progress
}

fn ratio(length: f64, base: f64) -> f64 {
    if base == 0.0 {
        return 1.0;
    }
    length / base
}

#[derive(Clone, Copy)]
struct AxisTransform {
    translate: f64,
    scale: f64,
}

#[derive(Clone, Copy)]
struct Side {
    start: f64,
    length: f64,
}

impl Side {
    fn centre(self) -> f64 {
        let half = self.length * HALF;
        self.start + half
    }
}

fn across(page_box: PageBox) -> Side {
    Side {
        start: page_box.left,
        length: page_box.width,
    }
}

fn down(page_box: PageBox) -> Side {
    Side {
        start: page_box.top,
        length: page_box.height,
    }
}

fn axis_transform(layout: Side, target: Side, around: Option<(Side, Side)>) -> AxisTransform {
    let mut drawn = layout;
    let mut stretch = 1.0;
    if let Some((parent_layout, parent_target)) = around {
        stretch = ratio(parent_target.length, parent_layout.length);
        let offset = layout.start - parent_layout.start;
        let start = parent_target.start + offset * stretch;
        let length = layout.length * stretch;
        drawn = Side { start, length };
    }
    let scale = ratio(target.length, drawn.length);
    let distance = target.centre() - drawn.centre();
    let translate = ratio(distance, stretch);
    AxisTransform { translate, scale }
}

fn frame_of(
    part: &MorphPart,
    around: Option<Around>,
    target: PageBox,
    progress: f64,
) -> MorphFrame {
    let sides_across = around.map(|around| (across(around.layout), across(around.target)));
    let sides_down = around.map(|around| (down(around.layout), down(around.target)));
    let x = axis_transform(across(part.layout), across(target), sides_across);
    let y = axis_transform(down(part.layout), down(target), sides_down);
    let radius = part.radius.map(|ends| radius_text(ends, target, progress));
    let shadow = part
        .shadow
        .map(|shadow| shadow_text(shadow, part.layout, target));
    MorphFrame {
        transform: transform_text(x, y),
        opacity: opacity_of(part.fade, progress),
        border_radius: radius,
        box_shadow: shadow,
    }
}

fn transform_text(x: AxisTransform, y: AxisTransform) -> String {
    let move_across = js_number(x.translate);
    let move_down = js_number(y.translate);
    let scale_across = js_number(x.scale);
    let scale_down = js_number(y.scale);
    format!("translate({move_across}px, {move_down}px) scale({scale_across}, {scale_down})")
}

fn opacity_of(fade: MorphFade, progress: f64) -> Option<f64> {
    match fade {
        MorphFade::Still => None,
        MorphFade::In => Some(faded_in(progress)),
        MorphFade::Out { from } => {
            let gone = faded_out(progress);
            let left = 1.0 - gone;
            Some(from * left)
        }
    }
}

fn faded_in(progress: f64) -> f64 {
    let share = progress / FADE_IN_END;
    let clamped = share.clamp(0.0, 1.0);
    let rest = clamped - 1.0;
    let square = rest * rest;
    let circle = 1.0 - square;
    circle.sqrt()
}

fn faded_out(progress: f64) -> f64 {
    let length = FADE_OUT_END - FADE_OUT_START;
    let share = (progress - FADE_OUT_START) / length;
    share.clamp(0.0, 1.0)
}

fn radius_text(ends: (f64, f64), target: PageBox, progress: f64) -> String {
    let (from, to) = ends;
    let radius = mixed(from, to, progress).max(0.0);
    let scaled = radius * PERCENT;
    let across = ratio(scaled, target.width);
    let down = ratio(scaled, target.height);
    let across = js_number(across);
    let down = js_number(down);
    format!("{across}% / {down}%")
}

fn shadow_text(shadow: MorphShadow, layout: PageBox, target: PageBox) -> String {
    let stretch_across = ratio(target.width, layout.width);
    let stretch_down = ratio(target.height, layout.height);
    let average = mixed(stretch_across, stretch_down, HALF);
    let x = js_number(ratio(shadow.x, stretch_across));
    let y = js_number(ratio(shadow.y, stretch_down));
    let blur = js_number(ratio(shadow.blur, average));
    let spread = js_number(ratio(shadow.spread, average));
    let color = shadow.color;
    format!("{x}px {y}px {blur}px {spread}px {color}")
}

#[cfg(test)]
mod tests {
    use super::{MORPH_TRANSITION, MorphFade, MorphPart, MorphPath, morph_course, morph_frames};
    use crate::motion::PageBox;

    const CARD: PageBox = PageBox {
        left: 0.0,
        top: 0.0,
        width: 100.0,
        height: 50.0,
    };

    const DIALOG: PageBox = PageBox {
        left: 100.0,
        top: 100.0,
        width: 200.0,
        height: 200.0,
    };

    const FRAME: MorphPart = MorphPart {
        layout: DIALOG,
        path: MorphPath::Between {
            from: CARD,
            to: DIALOG,
        },
        parent: None,
        fade: MorphFade::In,
        radius: Some((14.0, 18.0)),
        shadow: None,
    };

    #[test]
    fn course_runs_from_start_to_end() {
        let course = morph_course(&MORPH_TRANSITION);
        assert_eq!(course.milliseconds, 450.0);
        assert_eq!(course.progress.first(), Some(&0.0));
        assert_eq!(course.progress.last(), Some(&1.0));
    }

    #[test]
    fn starts_on_the_last_box_and_ends_at_rest() {
        let frames = morph_frames(&[FRAME], &[0.0, 1.0]);
        let first = &frames[0][0];
        assert_eq!(
            first.transform,
            "translate(-150px, -175px) scale(0.5, 0.25)"
        );
        assert_eq!(first.opacity, Some(0.0));
        assert_eq!(first.border_radius.as_deref(), Some("14% / 28%"));
        let last = &frames[0][1];
        assert_eq!(last.transform, "translate(0px, 0px) scale(1, 1)");
        assert_eq!(last.opacity, Some(1.0));
    }

    #[test]
    fn keeps_the_size_of_a_part_beside_the_corner() {
        let layout = PageBox {
            left: 120.0,
            top: 120.0,
            width: 40.0,
            height: 20.0,
        };
        let text = MorphPart {
            layout,
            path: MorphPath::Beside,
            parent: Some(0),
            fade: MorphFade::Still,
            radius: None,
            shadow: None,
        };
        let frames = morph_frames(&[FRAME, text], &[0.0]);
        assert_eq!(frames[1][0].transform, "translate(40px, 90px) scale(2, 4)");
    }
}
