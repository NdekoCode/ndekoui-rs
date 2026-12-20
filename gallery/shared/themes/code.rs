//! A stylesheet cut into pieces to tint, as `css-lines.tsx` cuts it: names
//! and punctuation in the text colour, values one step back.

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

/// `hsl(17 82% 45%)` is a name and its arguments. Any other value is one
/// piece.
fn value_pieces_of(value: &str) -> Vec<Piece> {
    let opening = value.find('(');
    let Some(opening) = opening else {
        return vec![soft(value)];
    };
    let (name, arguments) = value.split_at(opening);
    vec![plain(name), soft(arguments)]
}

/// The pieces of `  --name: value;`, when the line is a declaration.
fn declaration_pieces_of(line: &str) -> Option<Vec<Piece>> {
    let (property, rest) = line.split_once(": ")?;
    let value = rest.strip_suffix(';')?;
    let mut pieces = vec![plain(property), soft(": ")];
    pieces.extend(value_pieces_of(value));
    pieces.push(plain(";"));
    Some(pieces)
}

pub fn pieces_of(line: &str) -> Vec<Piece> {
    let declaration = declaration_pieces_of(line);
    declaration.unwrap_or_else(|| vec![plain(line)])
}
