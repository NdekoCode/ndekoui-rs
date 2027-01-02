use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[catalogue::select::PAGES, catalogue::sidebar::PAGES]);
}
