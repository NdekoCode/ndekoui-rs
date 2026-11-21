// Makes a blob: URL for the bytes Rust sends, as
// URL.createObjectURL(new Blob([bytes], { type })) does in React, and
// revokes it when new bytes come or the part goes.
let current = null;

function revoke() {
  if (current === null) {
    return;
  }
  URL.revokeObjectURL(current);
  current = null;
}

function urlOf(bytes, mediaType) {
  const array = new Uint8Array(bytes);
  const blob = new Blob([array], { type: mediaType });
  return URL.createObjectURL(blob);
}

while (true) {
  const message = await dioxus.recv();
  revoke();
  const isClosing = message.kind === 'close';
  if (isClosing) {
    return;
  }
  const hasBytes = message.bytes !== null;
  if (hasBytes) {
    current = urlOf(message.bytes, message.mediaType);
  }
  dioxus.send(current);
}
