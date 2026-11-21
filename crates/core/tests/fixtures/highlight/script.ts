// Fetch the open tasks of a project.
import { Atlas, type Task } from '@atlas/sdk';
import * as path from 'node:path';

export const LIMIT = 20;
let count = 0;
var legacy = null;

interface Options {
  project: string;
  limit?: number;
}

type Status = 'open' | 'done';

export async function listTasks(atlas: Atlas, options: Options): Promise<Task[]> {
  const { project, limit = LIMIT } = options;
  /* Ask the API */
  const tasks = await atlas.tasks.list({ project, limit });
  if (tasks.length === 0 && !options.limit) {
    return [];
  }
  const names = tasks.map((task) => task.name.trim());
  console.log(`Found ${names.length} tasks in ${project}`);
  return tasks.filter((task) => task.status !== 'done');
}

class Client extends Base implements Runner {
  private readonly token: string;
  constructor(token: string) {
    super();
    this.token = token;
  }
}

const value = 3.14 + 0xff * 2n;
const pattern = /^task-\d+$/i;
const isReady = true;
