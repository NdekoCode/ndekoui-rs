use ndekoui_dioxus::use_id;

/// An id for a clip path or a gradient, unique to one instance of a chart so two of them on a page
/// never share one. Characters that are not safe inside the `url(#...)` that points at the id are
/// dropped.
pub fn use_svg_id(name: &str) -> String {
    let id = use_id();
    let safe_id: String = id
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '_' || *character == '-'
        })
        .collect();
    format!("{name}-{safe_id}")
}
