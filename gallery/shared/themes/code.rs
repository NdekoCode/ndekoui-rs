#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Soft,
}

pub type Piece = (Tone, String);

fn plain(text: &str) -> Piece {
    (Tone::Plain, text.to_string())
}

fn soft(text: &str) -> Piece {
    (Tone::Soft, text.to_string())
}

fn value_pieces_of(value: &str) -> Vec<Piece> {
    let opening = value.find('(');
    let Some(opening) = opening else {
        return vec![soft(value)];
    };
    let (name, arguments) = value.split_at(opening);
    vec![plain(name), soft(arguments)]
}

fn declaration_pieces_of(line: &str) -> Option<Vec<Piece>> {
    let (property, rest) = line.split_once(": ")?;
    let value = rest.strip_suffix([';', ','])?;
    let end = &rest[value.len()..];
    let mut pieces = vec![plain(property), soft(": ")];
    pieces.extend(value_pieces_of(value));
    pieces.push(plain(end));
    Some(pieces)
}

pub fn pieces_of(line: &str) -> Vec<Piece> {
    let declaration = declaration_pieces_of(line);
    declaration.unwrap_or_else(|| vec![plain(line)])
}
