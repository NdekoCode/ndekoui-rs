use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::kanban::PAGES,
        catalogue::loading::PAGES,
        catalogue::menubar::PAGES,
        catalogue::modal::PAGES,
        catalogue::navbar::PAGES,
        catalogue::notes::PAGES,
    ]);
}
