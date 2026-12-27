import { ProtocolError, ProtocolErrorCode, Server, createMcpHandler, fromJsonSchema } from '@modelcontextprotocol/server';
import { CfWorkerJsonSchemaValidator } from '@modelcontextprotocol/server/validators/cf-worker';

import answers from './answers.json' with { type: 'json' };
import { Refusal, TOOLS } from './tools.js';

const CONNECT_PAGE = '/mcp/connect';
const MAX_BODY_BYTES = 64 * 1024;
const MAX_PROMPT_LENGTH = 500;

// The server is public and keeps no credentials: any page may call it.
const CORS_HEADERS = {
  'access-control-allow-origin': '*',
  'access-control-allow-methods': 'GET, POST, DELETE, OPTIONS',
  'access-control-allow-headers': '*',
  'access-control-expose-headers': '*',
  'access-control-max-age': '86400',
};

const validator = new CfWorkerJsonSchemaValidator();
const schemas = new Map();
for (const { name, inputSchema } of answers.tools) {
  schemas.set(name, fromJsonSchema(inputSchema, validator));
}
const prompts = answers.prompts.map(({ text, ...prompt }) => prompt);

function invalid(message) {
  return new ProtocolError(ProtocolErrorCode.InvalidParams, message);
}

function refused(message) {
  return { content: [{ type: 'text', text: message }], isError: true };
}

async function callTool({ name, arguments: given = {} }, framework, readFile) {
  const schema = schemas.get(name);
  if (!schema) {
    throw invalid(`There is no tool named ${name}`);
  }
  const checked = await schema['~standard'].validate(given);
  if (checked.issues) {
    const messages = checked.issues.map((issue) => issue.message);
    return refused(`These arguments do not fit ${name}: ${messages.join(', ')}`);
  }
  const args = { ...given, framework: given.framework ?? framework };
  try {
    const content = await TOOLS[name](args, readFile);
    return { content, isError: false };
  } catch (error) {
    if (error instanceof Refusal) {
      return refused(error.message);
    }
    throw error;
  }
}

function getPrompt({ name, arguments: given = {} }) {
  const prompt = answers.prompts.find((one) => one.name === name);
  if (!prompt) {
    throw invalid(`There is no prompt named ${name}`);
  }
  const [{ name: argument }] = prompt.arguments;
  const asked = given[argument] ?? '';
  const { length } = [...asked];
  const isUsable = length >= 1 && length <= MAX_PROMPT_LENGTH;
  if (!isUsable) {
    throw invalid(`${argument} must have from 1 to ${MAX_PROMPT_LENGTH} characters, not ${length}.`);
  }
  const text = prompt.text.replace('{asked}', () => asked);
  return { messages: [{ role: 'user', content: { type: 'text', text } }] };
}

function serverFor(framework, readFile) {
  const { serverInfo, instructions, tools } = answers;
  const server = new Server(serverInfo, { capabilities: { tools: {}, prompts: {} }, instructions });
  server.setRequestHandler('tools/list', () => ({ tools }));
  server.setRequestHandler('tools/call', ({ params }) => callTool(params, framework, readFile));
  server.setRequestHandler('prompts/list', () => ({ prompts }));
  server.setRequestHandler('prompts/get', ({ params }) => getPrompt(params));
  return server;
}

// MCP clients never ask for a page, so this is a person who opened the address.
function isBrowserVisit(request) {
  const accept = request.headers.get('accept') ?? '';
  return request.method === 'GET' && accept.includes('text/html');
}

export async function answerMcp(request, readFile) {
  const { searchParams } = new URL(request.url);
  if (request.method === 'OPTIONS') {
    return new Response(null, { status: 204, headers: CORS_HEADERS });
  }
  if (isBrowserVisit(request)) {
    return Response.redirect(new URL(CONNECT_PAGE, request.url), 307);
  }
  const framework = searchParams.get('framework');
  const handler = createMcpHandler(() => serverFor(framework, readFile), {
    maxRequestBodySize: MAX_BODY_BYTES,
    // It never announces a change, so no connection stays open for one.
    maxSubscriptions: 0,
  });
  const answer = await handler.fetch(request);
  const headers = new Headers(answer.headers);
  for (const [name, value] of Object.entries(CORS_HEADERS)) {
    headers.set(name, value);
  }
  return new Response(answer.body, { status: answer.status, headers });
}
