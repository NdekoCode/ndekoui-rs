import { MCP_HEADERS } from './headers.js';

const PERIOD_SECONDS = 60;
const TOO_MANY = {
  jsonrpc: '2.0',
  id: null,
  error: { code: -32000, message: 'Too many calls from this address. Try again in a minute.' },
};

// One visitor holds a whole /64 of IPv6 addresses, the first four groups.
function visitorOf(request) {
  const address = request.headers.get('cf-connecting-ip') ?? '';
  const isIpv6 = address.includes(':');
  if (!isIpv6) {
    return address;
  }
  const groups = address.split(':');
  return groups.slice(0, 4).join(':');
}

export async function isOverLimit(request, limiter) {
  const { success } = await limiter.limit({ key: visitorOf(request) });
  return !success;
}

export function tooManyCalls() {
  const headers = { ...MCP_HEADERS, 'retry-after': String(PERIOD_SECONDS) };
  return Response.json(TOO_MANY, { status: 429, headers });
}
