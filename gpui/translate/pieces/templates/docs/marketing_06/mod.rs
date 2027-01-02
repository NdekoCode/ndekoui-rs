use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

const READING_LINE_PX: f64 = 96.0;

fn follow_reading_script() -> Script {
    Script::run(|item| async move {
        let mut last = None;
        while !item.has_heard() {
            let index = page::read_index("[data-heading]", READING_LINE_PX);
            let headings = page::places_of("[data-heading]");
            if let Some(heading) = headings.get(index)
                && last.as_ref() != Some(&heading.value)
            {
                last = Some(heading.value.clone());
                let _ = item.send(heading.value.clone());
            }
            wait_ms(100).await;
        }
    })
}

const HEADING_GAP_PX: f64 = 64.0;

fn scroll_frame_script(heading_id: Option<&'static str>, behavior: &str, takes_focus: bool) {
    let glides = behavior == "smooth";
    let Some(heading_id) = heading_id else {
        page::scroll_around_to("[data-heading]", 0.0, glides);
        return;
    };
    let heading = format!("[data-heading=\"{heading_id}\"]");
    page::start_on(&heading, HEADING_GAP_PX, glides);
    if takes_focus {
        page::focus_on(&heading);
    }
}
