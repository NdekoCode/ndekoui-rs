use crate::kit::PreviewWidth;

fn is_compact(width: Option<&PreviewWidth>) -> bool {
    matches!(width, Some(PreviewWidth::Compact))
}

// NOTE: small previews sit two to a row. One left alone takes the whole row, so no row ends on a hole.
pub fn without_holes(widths: &[PreviewWidth]) -> Vec<PreviewWidth> {
    let mut placed = Vec::with_capacity(widths.len());
    let mut is_row_open = false;
    for (index, width) in widths.iter().enumerate() {
        let starts_row = is_compact(Some(width)) && !is_row_open;
        let has_partner = is_compact(widths.get(index + 1));
        let is_alone = starts_row && !has_partner;
        if is_alone {
            placed.push(PreviewWidth::Wide);
            continue;
        }
        placed.push(*width);
        is_row_open = starts_row;
    }
    placed
}
