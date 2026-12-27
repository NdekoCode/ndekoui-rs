import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';

// Starts `ndekoui mcp` on a registry folder and asks it questions one by one.
export async function startProgram(program, registry) {
  const running = spawn(program, ['mcp', '--registry', registry], {
    // Outside any project, so that no answer depends on one.
    cwd: '/',
    env: {},
    stdio: ['pipe', 'pipe', 'inherit'],
  });
  const waiting = new Map();
  const lines = createInterface({ input: running.stdout });
  lines.on('line', (line) => {
    const answer = JSON.parse(line);
    waiting.get(answer.id)?.resolve(answer);
    waiting.delete(answer.id);
  });
  running.on('exit', (code) => {
    for (const { reject } of waiting.values()) {
      reject(new Error(`${program} stopped with the code ${code}`));
    }
  });

  function send(message) {
    const line = JSON.stringify({ jsonrpc: '2.0', ...message });
    running.stdin.write(`${line}\n`);
  }

  let lastId = 0;
  function ask(method, params) {
    lastId += 1;
    const id = lastId;
    const answer = new Promise((resolve, reject) => {
      waiting.set(id, { resolve, reject });
    });
    send({ id, method, params });
    return answer;
  }

  const opened = await ask('initialize', {
    protocolVersion: '2025-11-25',
    capabilities: {},
    clientInfo: { name: 'ndekoui-tools', version: '1' },
  });
  send({ method: 'notifications/initialized' });

  return {
    opened: opened.result,
    ask,
    stop() {
      waiting.clear();
      running.kill();
    },
  };
}
