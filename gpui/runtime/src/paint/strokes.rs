//! `vector-effect="non-scaling-stroke"`: the renderer does not know it. Such a shape is written at
//! the size of the box, in a group that takes the scale of the drawing away.

use std::fmt::Write as _;

use super::outline::Reader;

const MARK: &str = r#"vector-effect="non-scaling-stroke""#;

type Scale = (f32, f32);

fn scale_points(points: &str, scale: Scale) -> String {
    let mut reader = Reader { rest: points };
    let mut scaled = String::new();
    while let Some((x, y)) = reader.spot() {
        let (x, y) = (x * scale.0, y * scale.1);
        let written = write!(scaled, "{x},{y} ");
        debug_assert!(written.is_ok());
    }
    scaled
}

/// The numbers of one command, `None` when there are no more.
fn scale_step(command: char, reader: &mut Reader, scale: Scale) -> Option<String> {
    let spot_count = match command.to_ascii_uppercase() {
        'M' | 'L' | 'T' => 1,
        'S' | 'Q' => 2,
        'C' => 3,
        'H' => return Some(format!("{} ", reader.number()? * scale.0)),
        'V' => return Some(format!("{} ", reader.number()? * scale.1)),
        'A' => {
            let (across, down) = reader.spot()?;
            let tilt = reader.number()?;
            let is_large = u8::from(reader.flag()?);
            let is_clockwise = u8::from(reader.flag()?);
            let (x, y) = reader.spot()?;
            let (across, down) = (across * scale.0, down * scale.1);
            let (x, y) = (x * scale.0, y * scale.1);
            return Some(format!(
                "{across} {down} {tilt} {is_large} {is_clockwise} {x} {y} "
            ));
        }
        _ => return None,
    };
    let mut step = String::new();
    for _ in 0..spot_count {
        let (x, y) = reader.spot()?;
        let (x, y) = (x * scale.0, y * scale.1);
        let written = write!(step, "{x} {y} ");
        debug_assert!(written.is_ok());
    }
    Some(step)
}

fn scale_path(outline: &str, scale: Scale) -> String {
    let mut reader = Reader { rest: outline };
    let mut scaled = String::new();
    while let Some(command) = reader.command() {
        scaled.push(command);
        while let Some(step) = scale_step(command, &mut reader, scale) {
            scaled.push_str(&step);
        }
    }
    scaled
}

fn scale_number(text: &str, scale: f32) -> String {
    let number: f32 = text.parse().unwrap_or_default();
    (number * scale).to_string()
}

/// The tag with the value of one attribute changed, when it has it.
fn with_value(tag: &str, name: &str, change: impl Fn(&str) -> String) -> Option<String> {
    let opening = format!(r#" {name}=""#);
    let start = tag.find(&opening)? + opening.len();
    let length = tag[start..].find('"')?;
    let end = start + length;
    let changed = change(&tag[start..end]);
    Some(format!("{}{changed}{}", &tag[..start], &tag[end..]))
}

fn scale_line(tag: &str, scale: Scale) -> Option<String> {
    let tag = with_value(tag, "x1", |x| scale_number(x, scale.0))?;
    let tag = with_value(&tag, "x2", |x| scale_number(x, scale.0))?;
    let tag = with_value(&tag, "y1", |y| scale_number(y, scale.1))?;
    with_value(&tag, "y2", |y| scale_number(y, scale.1))
}

fn scale_tag(tag: &str, scale: Scale) -> Option<String> {
    if tag.starts_with("<line") {
        return scale_line(tag, scale);
    }
    let path = with_value(tag, "d", |outline| scale_path(outline, scale));
    path.or_else(|| with_value(tag, "points", |points| scale_points(points, scale)))
}

/// The shapes of a drawing `scale` times as large, with the strokes that keep their width.
pub(super) fn keep_strokes(body: &str, scale: Scale) -> String {
    let (across, down) = scale;
    let is_drawn = across > 0.0 && down > 0.0;
    let has_marks = body.contains(MARK);
    if !is_drawn || !has_marks {
        return body.to_string();
    }
    let back = format!(r#"<g transform="scale({} {})">"#, 1.0 / across, 1.0 / down);
    let mut kept = String::with_capacity(body.len());
    let mut is_open = false;
    for piece in body.split_inclusive('>') {
        let start = piece.find('<').unwrap_or_default();
        let (before, tag) = piece.split_at(start);
        kept.push_str(before);
        let is_marked = tag.contains(MARK) && !tag.contains(" transform=");
        let scaled = is_marked.then(|| scale_tag(tag, scale)).flatten();
        if let Some(scaled) = scaled {
            kept.push_str(&back);
            kept.push_str(&scaled);
            is_open = true;
        } else {
            kept.push_str(tag);
        }
        let is_end = tag.starts_with("</") || tag.ends_with("/>");
        if is_open && is_end {
            kept.push_str("</g>");
            is_open = false;
        }
    }
    kept
}
