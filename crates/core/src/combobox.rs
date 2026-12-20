use crate::popup::OpenChangeReason;

pub fn contains(item: &str, query: &str, equal: impl Fn(&str, &str) -> bool) -> bool {
    if query.is_empty() {
        return true;
    }
    let item_chars: Vec<char> = item.chars().collect();
    let query_length = query.chars().count();
    if query_length > item_chars.len() {
        return false;
    }
    let last_start = item_chars.len() - query_length;
    for start in 0..=last_start {
        let end = start + query_length;
        let slice: String = item_chars[start..end].iter().collect();
        if equal(&slice, query) {
            return true;
        }
    }
    false
}

pub fn keeps_single(
    item: &str,
    query: &str,
    selected: Option<&str>,
    equal: impl Fn(&str, &str) -> bool,
) -> bool {
    if query.is_empty() {
        return true;
    }
    let selected = selected.unwrap_or_default();
    let has_selected = !selected.is_empty();
    let same_length = selected.chars().count() == query.chars().count();
    let names_selected = has_selected && same_length;
    if names_selected {
        let holds_query = contains(selected, query, &equal);
        if holds_query {
            return true;
        }
    }
    contains(item, query, equal)
}

pub fn base_equal(left: &str, right: &str) -> bool {
    let left = fold(left);
    let right = fold(right);
    left == right
}

fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for character in text.chars() {
        let is_ignored = is_ignored_character(character);
        if is_ignored {
            continue;
        }
        let base = base_letter(character);
        for lower in base.to_lowercase() {
            folded.push(lower);
        }
    }
    folded
}

fn is_ignored_character(character: char) -> bool {
    let is_punctuation = character.is_ascii_punctuation();
    let is_space = character.is_whitespace();
    is_punctuation || is_space
}

fn base_letter(character: char) -> char {
    match character {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => 'A',
        'ç' | 'ć' | 'č' => 'c',
        'Ç' | 'Ć' | 'Č' => 'C',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ė' | 'Ę' | 'Ě' => 'E',
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' => 'i',
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' | 'Į' => 'I',
        'ñ' | 'ń' | 'ň' => 'n',
        'Ñ' | 'Ń' | 'Ň' => 'N',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ő' => 'O',
        'ś' | 'š' => 's',
        'Ś' | 'Š' => 'S',
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' | 'Ů' | 'Ű' => 'U',
        'ý' | 'ÿ' => 'y',
        'Ý' | 'Ÿ' => 'Y',
        'ź' | 'ż' | 'ž' => 'z',
        'Ź' | 'Ż' | 'Ž' => 'Z',
        _ => character,
    }
}

pub fn chip_navigation_keys(is_rtl: bool) -> (&'static str, &'static str) {
    if is_rtl {
        return ("ArrowRight", "ArrowLeft");
    }
    ("ArrowLeft", "ArrowRight")
}

pub fn index_after_chip_removal(index: usize, count: usize) -> Option<usize> {
    let is_last = index + 1 >= count;
    if !is_last {
        return Some(index);
    }
    count.checked_sub(2)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipFocus {
    Stay,
    Chip(usize),
    Input,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChipKeyAction {
    pub focus: ChipFocus,
    pub removes: bool,
    pub opens: bool,
    pub prevents_default: bool,
    pub stops: bool,
}

impl ChipKeyAction {
    fn focus(focus: ChipFocus) -> Self {
        Self {
            focus,
            removes: false,
            opens: false,
            prevents_default: false,
            stops: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ChipKey<'a> {
    pub key: &'a str,
    pub has_command_modifier: bool,
    pub index: usize,
    pub chip_count: usize,
    pub value_count: usize,
    pub is_rtl: bool,
}

pub fn chip_key_down(key: ChipKey<'_>) -> ChipKeyAction {
    let (previous_key, next_key) = chip_navigation_keys(key.is_rtl);
    if key.key == previous_key {
        let mut action = ChipKeyAction::focus(ChipFocus::Input);
        action.prevents_default = true;
        let has_previous = key.index > 0;
        if has_previous {
            action.focus = ChipFocus::Chip(key.index - 1);
        }
        return action;
    }
    if key.key == next_key {
        let mut action = ChipKeyAction::focus(ChipFocus::Input);
        action.prevents_default = true;
        let has_next = key.index + 1 < key.chip_count;
        if has_next {
            action.focus = ChipFocus::Chip(key.index + 1);
        }
        return action;
    }
    let is_backspace = key.key == "Backspace";
    let is_delete = key.key == "Delete";
    let removes = is_backspace || is_delete;
    if removes {
        let next = index_after_chip_removal(key.index, key.value_count);
        let focus = next.map_or(ChipFocus::Input, ChipFocus::Chip);
        let mut action = ChipKeyAction::focus(focus);
        action.removes = true;
        action.prevents_default = true;
        action.stops = true;
        return action;
    }
    let is_enter = key.key == "Enter";
    let is_space = key.key == " ";
    let returns = is_enter || is_space;
    if returns {
        let mut action = ChipKeyAction::focus(ChipFocus::Input);
        action.prevents_default = true;
        action.stops = true;
        return action;
    }
    let is_down = key.key == "ArrowDown";
    let is_up = key.key == "ArrowUp";
    let opens = is_down || is_up;
    if opens {
        let mut action = ChipKeyAction::focus(ChipFocus::Input);
        action.opens = true;
        action.prevents_default = true;
        action.stops = true;
        return action;
    }
    let is_character = key.key.chars().count() == 1;
    let is_printable = is_character && !key.has_command_modifier;
    if is_printable {
        return ChipKeyAction::focus(ChipFocus::Input);
    }
    ChipKeyAction::focus(ChipFocus::Stay)
}

pub fn chip_from_input(
    key: &str,
    caret: usize,
    value_count: usize,
    chip_count: usize,
    is_rtl: bool,
) -> Option<usize> {
    let (previous_key, _) = chip_navigation_keys(is_rtl);
    let is_previous = key == previous_key;
    let at_start = caret == 0;
    let has_values = value_count > 0;
    let steps_back = is_previous && at_start;
    let reaches_chip = steps_back && has_values;
    if !reaches_chip {
        return None;
    }
    chip_count.checked_sub(1)
}

pub fn filter_indices(
    labels: &[&str],
    query: &str,
    selected: Option<&str>,
    equal: impl Fn(&str, &str) -> bool,
) -> Vec<usize> {
    let query = query.trim();
    let mut kept = Vec::new();
    for (index, label) in labels.iter().enumerate() {
        let keeps = keeps_single(label, query, selected, &equal);
        if keeps {
            kept.push(index);
        }
    }
    kept
}

pub fn toggled(values: &[String], value: &str) -> Vec<String> {
    let is_chosen = values.iter().any(|held| held == value);
    if !is_chosen {
        let mut next = values.to_vec();
        next.push(value.to_string());
        return next;
    }
    let mut next = Vec::with_capacity(values.len());
    for held in values {
        let is_pressed = held == value;
        if !is_pressed {
            next.push(held.clone());
        }
    }
    next
}

pub fn without_index(values: &[String], index: usize) -> Vec<String> {
    let mut next = values.to_vec();
    let is_inside = index < next.len();
    if is_inside {
        next.remove(index);
    }
    next
}

#[derive(Clone, Copy, Debug)]
pub struct ClosedInput<'a> {
    pub multiple: bool,
    pub inside_popup: bool,
    pub text: &'a str,
    pub selected_label: &'a str,
}

pub fn input_after_close(input: ClosedInput<'_>) -> Option<String> {
    let has_text = !input.text.is_empty();
    let empties = input.multiple || input.inside_popup;
    if empties {
        return has_text.then(String::new);
    }
    let shows_label = input.text == input.selected_label;
    if shows_label {
        return None;
    }
    Some(input.selected_label.to_string())
}

pub fn close_reaches_focus_manager(reason: OpenChangeReason) -> bool {
    let is_pick = reason == OpenChangeReason::ItemPress;
    let is_cancel = reason == OpenChangeReason::CancelOpen;
    let is_plain = reason == OpenChangeReason::None;
    let through_store = is_pick || is_cancel || is_plain;
    !through_store
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_floating_root_close_reaches_the_focus_manager() {
        assert!(close_reaches_focus_manager(OpenChangeReason::EscapeKey));
        assert!(close_reaches_focus_manager(OpenChangeReason::TriggerPress));
        assert!(!close_reaches_focus_manager(OpenChangeReason::ItemPress));
        assert!(!close_reaches_focus_manager(OpenChangeReason::CancelOpen));
        assert!(!close_reaches_focus_manager(OpenChangeReason::None));
    }

    fn owned(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn filter_indices_keeps_the_matching_items() {
        let labels = ["Website redesign", "Mobile app", "Brand refresh"];
        assert_eq!(
            filter_indices(&labels, " re ", None, base_equal),
            vec![0, 2]
        );
        assert_eq!(filter_indices(&labels, "", None, base_equal), vec![0, 1, 2]);
        assert!(filter_indices(&labels, "zzz", None, base_equal).is_empty());
    }

    #[test]
    fn filter_indices_keeps_all_on_the_chosen_label() {
        let labels = ["Website redesign", "Mobile app", "Brand refresh"];
        let kept = filter_indices(&labels, "Mobile app", Some("Mobile app"), base_equal);
        assert_eq!(kept, vec![0, 1, 2]);
        let typed = filter_indices(&labels, "Mobile app", None, base_equal);
        assert_eq!(typed, vec![1]);
    }

    #[test]
    fn toggled_adds_or_removes_the_value() {
        let values = owned(&["design", "docs"]);
        assert_eq!(toggled(&values, "bug"), owned(&["design", "docs", "bug"]));
        assert_eq!(toggled(&values, "design"), owned(&["docs"]));
    }

    #[test]
    fn without_index_removes_one_value() {
        let values = owned(&["design", "docs"]);
        assert_eq!(without_index(&values, 0), owned(&["docs"]));
        assert_eq!(without_index(&values, 5), values);
    }

    #[test]
    fn input_after_close_follows_the_input_place() {
        let mut input = ClosedInput {
            multiple: true,
            inside_popup: false,
            text: "de",
            selected_label: "",
        };
        assert_eq!(input_after_close(input), Some(String::new()));
        input.text = "";
        assert_eq!(input_after_close(input), None);
        input.multiple = false;
        input.inside_popup = true;
        input.text = "mob";
        assert_eq!(input_after_close(input), Some(String::new()));
        input.inside_popup = false;
        input.selected_label = "Mobile app";
        assert_eq!(input_after_close(input), Some("Mobile app".to_string()));
        input.text = "Mobile app";
        assert_eq!(input_after_close(input), None);
    }

    fn key(name: &str, index: usize, count: usize) -> ChipKey<'_> {
        ChipKey {
            key: name,
            has_command_modifier: false,
            index,
            chip_count: count,
            value_count: count,
            is_rtl: false,
        }
    }

    #[test]
    fn contains_finds_a_slice_by_the_comparison() {
        assert!(contains("TypeScript", "scr", base_equal));
        assert!(contains("Crème brûlée", "creme", base_equal));
        assert!(!contains("Rust", "go", base_equal));
        assert!(contains("Rust", "", base_equal));
        assert!(!contains("Go", "Golang", base_equal));
    }

    #[test]
    fn base_equal_ignores_case_accents_and_punctuation() {
        assert!(base_equal("Évry", "evry"));
        assert!(base_equal("e-mail", "email"));
        assert!(!base_equal("a", "b"));
    }

    #[test]
    fn a_query_naming_the_chosen_item_keeps_every_item() {
        assert!(keeps_single("Svelte", "react", Some("React"), base_equal));
        assert!(!keeps_single("Svelte", "rea", Some("React"), base_equal));
        assert!(keeps_single("React", "rea", Some("React"), base_equal));
        assert!(keeps_single("Svelte", "", None, base_equal));
        assert!(!keeps_single("Svelte", "vue", None, base_equal));
    }

    #[test]
    fn removal_moves_to_the_next_chip_or_the_one_before() {
        assert_eq!(index_after_chip_removal(0, 3), Some(0));
        assert_eq!(index_after_chip_removal(2, 3), Some(1));
        assert_eq!(index_after_chip_removal(0, 1), None);
    }

    #[test]
    fn arrows_step_between_chips_and_out_to_the_input() {
        assert_eq!(
            chip_key_down(key("ArrowLeft", 1, 3)).focus,
            ChipFocus::Chip(0)
        );
        assert_eq!(
            chip_key_down(key("ArrowLeft", 0, 3)).focus,
            ChipFocus::Input
        );
        assert_eq!(
            chip_key_down(key("ArrowRight", 1, 3)).focus,
            ChipFocus::Chip(2)
        );
        assert_eq!(
            chip_key_down(key("ArrowRight", 2, 3)).focus,
            ChipFocus::Input
        );
        let mut rtl = key("ArrowLeft", 1, 3);
        rtl.is_rtl = true;
        assert_eq!(chip_key_down(rtl).focus, ChipFocus::Chip(2));
    }

    #[test]
    fn backspace_removes_the_chip() {
        let action = chip_key_down(key("Backspace", 2, 3));
        assert!(action.removes);
        assert_eq!(action.focus, ChipFocus::Chip(1));
        let last = chip_key_down(key("Delete", 0, 1));
        assert!(last.removes);
        assert_eq!(last.focus, ChipFocus::Input);
    }

    #[test]
    fn other_keys_go_back_to_the_input() {
        let down = chip_key_down(key("ArrowDown", 0, 2));
        assert!(down.opens);
        assert_eq!(down.focus, ChipFocus::Input);
        assert_eq!(chip_key_down(key("Enter", 0, 2)).focus, ChipFocus::Input);
        assert_eq!(chip_key_down(key("a", 0, 2)).focus, ChipFocus::Input);
        let mut command = key("a", 0, 2);
        command.has_command_modifier = true;
        assert_eq!(chip_key_down(command).focus, ChipFocus::Stay);
        assert_eq!(chip_key_down(key("Tab", 0, 2)).focus, ChipFocus::Stay);
    }

    #[test]
    fn the_input_reaches_the_last_chip_from_its_start() {
        assert_eq!(chip_from_input("ArrowLeft", 0, 2, 2, false), Some(1));
        assert_eq!(chip_from_input("ArrowLeft", 1, 2, 2, false), None);
        assert_eq!(chip_from_input("ArrowLeft", 0, 0, 0, false), None);
        assert_eq!(chip_from_input("ArrowRight", 0, 2, 2, false), None);
    }
}
