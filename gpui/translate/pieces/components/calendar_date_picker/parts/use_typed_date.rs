use ndekoui_gpui::script::Script;

/// The machine writes the day before the month, except for American English.
fn locale_order_script() -> Script {
    Script::run(|item| async move {
        let locale = std::env::var("LANG").unwrap_or_default();
        let _ = item.send(!locale.starts_with("en_US"));
    })
}
