use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::checkbox::PAGES,
        catalogue::color_picker::PAGES,
        catalogue::command_palette::PAGES,
        catalogue::comment::PAGES,
        catalogue::context_menu::PAGES,
        catalogue::crypto::PAGES,
    ]);
}
