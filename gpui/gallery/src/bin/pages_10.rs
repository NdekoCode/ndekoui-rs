use ndekoui_gpui_gallery::catalogue;
use ndekoui_gpui_gallery::stage::start;

fn main() {
    start(&[
        catalogue::calendar_date_picker::PAGES,
        catalogue::card::PAGES,
        catalogue::carousel::PAGES,
        catalogue::cascader::PAGES,
        catalogue::chart::PAGES,
    ]);
}
