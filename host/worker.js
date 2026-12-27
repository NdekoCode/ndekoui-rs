const ASKED_PART = /^bytes=(\d+)-(\d*)$/;

// Safari plays a recording only when the host can send a part of it, which
// Cloudflare's own files cannot.
async function partOf(file, asked) {
  const headers = new Headers(file.headers);
  headers.set('accept-ranges', 'bytes');
  if (!asked) {
    return new Response(file.body, { headers });
  }
  const bytes = await file.arrayBuffer();
  const size = bytes.byteLength;
  const first = Number(asked[1]);
  let last = size - 1;
  if (asked[2]) {
    last = Math.min(last, Number(asked[2]));
  }
  if (first > last) {
    return new Response(null, { status: 416, headers: { 'content-range': `bytes */${size}` } });
  }
  headers.set('content-range', `bytes ${first}-${last}/${size}`);
  headers.delete('content-length');
  return new Response(bytes.slice(first, last + 1), { status: 206, headers });
}

export default {
  async fetch(request, env) {
    const file = await env.ASSETS.fetch(new URL(request.url));
    if (!file.ok) {
      return file;
    }
    const asked = ASKED_PART.exec(request.headers.get('range') ?? '');
    return partOf(file, asked);
  },
};
