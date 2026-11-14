//! Splits a class into its variants, its important mark and its base name,
//! as tailwind-merge's `parseClassName` does.

const MODIFIER_SEPARATOR: u8 = b':';
const POSTFIX_SEPARATOR: u8 = b'/';
const IMPORTANT: char = '!';

pub struct ParsedClass<'a> {
    /// The variants before the base name, such as `hover` and `md`.
    pub modifiers: Vec<&'a str>,
    /// A `!` at the end of the base name, or at its start as in Tailwind 3.
    pub has_important_modifier: bool,
    pub base_class_name: &'a str,
    /// Where the base name has its last `/` outside brackets and
    /// parentheses, as in `bg-black/50`. It is counted before a leading `!`
    /// is removed, as tailwind-merge counts it.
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
