use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::accordion::PAGES,
        catalogue::activity::PAGES,
        catalogue::agent::PAGES,
        catalogue::ai_studio::PAGES,
        catalogue::alert::PAGES,
    ]);
}
