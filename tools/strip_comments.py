"""Removes the comments of Rust files.

Usage: python3 -I tools/strip_comments.py <file or folder>...

Three kinds stay: a `// NOTE:` with the lines under it, the mark of a
generated file, and the doc comments clap and schemars turn into text a
person or an AI editor reads."""
import re
import sys
from pathlib import Path

TOKEN = re.compile(
    r"""(?P<raw>\b(?:b|c)?r(?P<hashes>\#*)"[\s\S]*?"(?P=hashes))
      | (?P<string>"(?:\\[\s\S]|[^"\\])*")
      | (?P<char>'(?:\\u\{[^}]*\}|\\x[0-9a-fA-F]{2}|\\.|[^\\'\n])')
      | (?P<line>//[^\n]*)
      | (?P<block>/\*)""",
    re.VERBOSE,
)
BLOCK_EDGE = re.compile(r"/\*|\*/")
SHOWN_TYPE = re.compile(r"#\[derive\([^)]*\b(?:Args|Parser|Subcommand|ValueEnum|JsonSchema)\b[^)]*\)\]")
KEPT_STARTS = ("// NOTE:", "// @generated")
OPENINGS = ("{", "(", "[")
CLOSINGS = ("}", ")", "]")


def end_of_block(text, start):
    depth = 0
    for edge in BLOCK_EDGE.finditer(text, start):
        depth += 1 if edge.group() == "/*" else -1
        if depth == 0:
            return edge.end()
    raise ValueError("a comment is never closed")


def scan(text):
    """The comments, and the text with its strings and comments blanked."""
    comments = []
    blanked = list(text)
    position = 0
    while True:
        token = TOKEN.search(text, position)
        if token is None:
            break
        position = token.end()
        if token["block"]:
            position = end_of_block(text, token.start())
        if token["block"] or token["line"]:
            comments.append((token.start(), position))
        for index in range(token.start(), position):
            if text[index] != "\n":
                blanked[index] = " "
    return comments, "".join(blanked)


def shown_ranges(blanked):
    """Where the types whose doc comments become text start and end."""
    ranges = []
    for derive in SHOWN_TYPE.finditer(blanked):
        depth = 0
        for index in range(blanked.index("{", derive.end()), len(blanked)):
            if blanked[index] == "{":
                depth += 1
            if blanked[index] == "}":
                depth -= 1
            if depth == 0:
                break
        code_before = blanked[: derive.start()].rstrip()
        ranges.append((len(code_before), index))
    return ranges


def kept_comments(text, comments, blanked):
    shown = shown_ranges(blanked)
    kept = set()
    previous_end = None
    for start, end in comments:
        comment = text[start:end]
        is_plain = comment.startswith("//") and not comment.startswith(("///", "//!"))
        is_next_line = previous_end is not None and text[previous_end:start].strip() == "" and text.count("\n", previous_end, start) == 1
        continues_note = is_plain and is_next_line
        is_shown = comment.startswith("///") and any(low <= start < high for low, high in shown)
        if comment.startswith(KEPT_STARTS) or continues_note or is_shown:
            kept.add(start)
            previous_end = end if is_plain else None
    return kept


def without_comments(text):
    comments, blanked = scan(text)
    kept = kept_comments(text, comments, blanked)
    removed = [(start, end) for start, end in comments if start not in kept]
    if not removed:
        return text
    marked = []
    position = 0
    for start, end in removed:
        marked.append(text[position:start])
        marked.append("\0")
        position = end
    marked.append(text[position:])
    lines = []
    follows_removal = False
    for line in "".join(marked).split("\n"):
        code = line.replace("\0", "").rstrip()
        was_comment = "\0" in line and code == ""
        if was_comment:
            follows_removal = True
            continue
        has_no_code_above = not lines or lines[-1].strip() == "" or lines[-1].endswith(OPENINGS)
        if follows_removal and code == "" and has_no_code_above:
            continue
        is_closing = code.lstrip().startswith(CLOSINGS)
        if follows_removal and is_closing and lines and lines[-1].strip() == "":
            lines.pop()
        follows_removal = False
        lines.append(code if "\0" in line else line)
    return "\n".join(lines)


def strip_file(path):
    before = path.read_text()
    after = without_comments(before)
    if after != before:
        path.write_text(after)
    return after != before


def rust_files(arguments):
    for argument in map(Path, arguments):
        yield from sorted(argument.rglob("*.rs")) if argument.is_dir() else [argument]


if __name__ == "__main__":
    changed = [path for path in rust_files(sys.argv[1:]) if strip_file(path)]
    print(f"{len(changed)} files changed")
