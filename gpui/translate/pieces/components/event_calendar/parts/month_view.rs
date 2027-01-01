fn cell_content_class_of(fill_height: bool) -> fn() -> Look {
    if fill_height {
        return cell_content_fill_look;
    }
    cell_content_look
}
