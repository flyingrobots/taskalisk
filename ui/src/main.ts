import { initDefaultContext } from '@flyingrobots/bijou-node';
import { run } from '@flyingrobots/bijou-tui';
import { createTaskaliskApp } from './app.js';

const ctx = initDefaultContext();

await run(createTaskaliskApp(ctx), { mouse: true });
