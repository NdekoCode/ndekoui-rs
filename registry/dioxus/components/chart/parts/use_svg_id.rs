use ndekoui_dioxus::use_id;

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
