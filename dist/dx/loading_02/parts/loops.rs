#![allow(dead_code, reason = "each mark uses only some of the keyframe fields")]

#[derive(Clone, Debug, Default)]
pub struct Frame<'a> {
    pub transform: Option<String>,
    pub opacity: Option<f64>,
    pub offset: f64,
    pub easing: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct LoopSpec {
    pub selector: &'static str,
    pub index: usize,
    pub keyframes: String,
    pub fallback: Option<String>,
    pub duration_ms: f64,
    pub delay_ms: f64,
}

fn frame_json(frame: &Frame<'_>) -> String {
    let mut fields = Vec::new();
    if let Some(transform) = &frame.transform {
        let field = format!("\"transform\":\"{transform}\"");
        fields.push(field);
    }
    if let Some(opacity) = frame.opacity {
        let field = format!("\"opacity\":{opacity}");
        fields.push(field);
    }
    let offset = format!("\"offset\":{}", frame.offset);
    fields.push(offset);
    if let Some(easing) = frame.easing {
        let field = format!("\"easing\":\"{easing}\"");
        fields.push(field);
    }
    let body = fields.join(",");
    format!("{{{body}}}")
}

pub fn keyframes_json(frames: &[Frame<'_>]) -> String {
    let objects: Vec<String> = frames.iter().map(frame_json).collect();
    let body = objects.join(",");
    format!("[{body}]")
}

fn spec_json(spec: &LoopSpec) -> String {
    let fallback = spec.fallback.as_deref();
    let fallback = fallback.unwrap_or("null");
    let timing = format!(
        "{{\"duration\":{},\"delay\":{}}}",
        spec.duration_ms, spec.delay_ms
    );
    format!(
        "[\"{}\",{},{},{},{timing}]",
        spec.selector, spec.index, spec.keyframes, fallback
    )
}

pub fn specs_json(specs: &[LoopSpec]) -> String {
    let entries: Vec<String> = specs.iter().map(spec_json).collect();
    let body = entries.join(",");
    format!("[{body}]")
}
