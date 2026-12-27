"""Drops the custom sections (names, link data) of wasm files, in place.
Usage: python3 -I strip-sections.py <file> ...
"""
import sys
from pathlib import Path

HEADER_SIZE = 8
CUSTOM_SECTION = 0


def number_at(data, at):
    value = 0
    shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, at


def without_custom_sections(data):
    kept = [data[:HEADER_SIZE]]
    at = HEADER_SIZE
    while at < len(data):
        size, body = number_at(data, at + 1)
        end = body + size
        if data[at] != CUSTOM_SECTION:
            kept.append(data[at:end])
        at = end
    return b''.join(kept)


def main():
    files = [Path(name) for name in sys.argv[1:]]
    before = 0
    after = 0
    for file in files:
        data = file.read_bytes()
        stripped = without_custom_sections(data)
        file.write_bytes(stripped)
        before += len(data)
        after += len(stripped)
    print(f'{len(files)} programs, {before} bytes before, {after} after')


main()
