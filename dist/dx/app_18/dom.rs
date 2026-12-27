use dioxus::prelude::*;

const SHOW_VIDEO: &str = r#"
document.querySelector("[data-course-video]")?.scrollIntoView({ block: "nearest" });
"#;

pub fn show_video() {
    document::eval(SHOW_VIDEO);
}
