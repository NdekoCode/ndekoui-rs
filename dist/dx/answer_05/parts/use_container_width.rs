use ndekoui_dioxus::motion::MeasuredSize;

pub fn container_width_of(size: Option<MeasuredSize>, fallback: f64) -> f64 {
    let Some(size) = size else {
        return fallback;
    };
    size.width
}
