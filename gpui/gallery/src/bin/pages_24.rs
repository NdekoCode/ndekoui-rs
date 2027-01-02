use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::trading::PAGES,
        catalogue::tree::PAGES,
        catalogue::user_menu::PAGES,
        catalogue::video_player::PAGES,
        catalogue::voice::PAGES,
    ]);
}
