import { Atlas } from '@atlas/sdk';

const atlas = new Atlas({ token: process.env.ATLAS_TOKEN });

const tasks = await atlas.tasks.list({ project: 'website-redesign' });