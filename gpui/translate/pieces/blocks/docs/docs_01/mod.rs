use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;

const READING_LINE_PX: f64 = 96.0;

fn follow_reading_script() -> Script {
    Script::run(|item| async move {
        let mut last = 0;
        while !item.has_heard() {
            let index = page::read_index("[data-heading]", READING_LINE_PX);
            if index != last {
                last = index;
                let _ = item.send(index);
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

const WIDE_FROM_PX: f64 = 768.0;

fn watch_width_script() -> Script {
    Script::run(|item| async move {
        while !item.has_heard() {
            let is_wide = page::window_width() >= WIDE_FROM_PX;
            if is_wide {
                let _ = item.send(true);
                return;
            }
            wait_ms(150).await;
        }
    })
}

fn open_in_new_tab_script(href: &str) {
    page::open(href);
}
