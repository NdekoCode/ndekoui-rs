const MODIFIER_SEPARATOR: u8 = b':';
const POSTFIX_SEPARATOR: u8 = b'/';
const IMPORTANT: char = '!';

pub struct ParsedClass<'a> {
    pub modifiers: Vec<&'a str>,
    pub has_important_modifier: bool,
    pub base_class_name: &'a str,
    pub postfix_position: Option<usize>,
}

pub fn parse_class_name(class_name: &str) -> ParsedClass<'_> {
    let mut modifiers = Vec::new();
    let mut bracket_depth: i32 = 0;
    let mut parenthesis_depth: i32 = 0;
    let mut modifier_start = 0;
    let mut last_postfix: Option<usize> = None;

    for (index, byte) in class_name.bytes().enumerate() {
        let is_outside_brackets = bracket_depth == 0;
        let is_outside_parentheses = parenthesis_depth == 0;
        let is_top_level = is_outside_brackets && is_outside_parentheses;
        if is_top_level {
            if byte == MODIFIER_SEPARATOR {
                let modifier = &class_name[modifier_start..index];
                modifiers.push(modifier);
                modifier_start = index + 1;
                continue;
            }
            if byte == POSTFIX_SEPARATOR {
                last_postfix = Some(index);
                continue;
            }
        }
        match byte {
            b'[' => bracket_depth += 1,
            b']' => bracket_depth -= 1,
            b'(' => parenthesis_depth += 1,
            b')' => parenthesis_depth -= 1,
            _ => {}
        }
    }

    let with_important = &class_name[modifier_start..];
    let (base_class_name, has_important_modifier) = without_important(with_important);
    let in_base = last_postfix.filter(|&position| position > modifier_start);
    let postfix_position = in_base.map(|position| position - modifier_start);
    ParsedClass {
        modifiers,
        has_important_modifier,
        base_class_name,
        postfix_position,
    }
}

fn without_important(name: &str) -> (&str, bool) {
    if let Some(base) = name.strip_suffix(IMPORTANT) {
        return (base, true);
    }
    if let Some(base) = name.strip_prefix(IMPORTANT) {
        return (base, true);
    }
    (name, false)
}
