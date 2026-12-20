use crate::collapsible::SizeVariables;

pub const ACCORDION_PANEL_VARIABLES: SizeVariables = SizeVariables {
    height: "--accordion-panel-height",
    width: "--accordion-panel-width",
};

pub const NO_INDEX: i32 = -1;

pub fn next_value(current: &[String], item: &str, next_open: bool, multiple: bool) -> Vec<String> {
    if !multiple {
        return single_next_value(current, item);
    }
    if next_open {
        let mut next = current.to_vec();
        next.push(item.to_owned());
        return next;
    }
    let mut next = current.to_vec();
    next.retain(|value| value != item);
    next
}

fn single_next_value(current: &[String], item: &str) -> Vec<String> {
    let first = current.first();
    let is_open_item = first.is_some_and(|value| value == item);
    if is_open_item {
        return Vec::new();
    }
    vec![item.to_owned()]
}

pub fn is_item_open(value: &[String], item: &str) -> bool {
    value.iter().any(|open| open == item)
}

pub fn item_index(has_mounted: bool, items: &[String], id: &str) -> i32 {
    if !has_mounted {
        return NO_INDEX;
    }
    let position = items.iter().position(|entry| entry == id);
    let Some(position) = position else {
        return NO_INDEX;
    };
    let index = i32::try_from(position);
    index.unwrap_or(NO_INDEX)
}
