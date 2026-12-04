import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createTestContext } from '@flyingrobots/bijou/adapters/test';
import { generateRfcMockups } from '../src/rfc-mockups.js';

const here = fileURLToPath(new URL('.', import.meta.url));
const outDir = resolve(here, '../../docs/rfc/mockups');

const ctx = createTestContext({
  mode: 'interactive',
  colorScheme: 'dark',
  runtime: { columns: 92, rows: 26 },
});

const mockups = generateRfcMockups(ctx);
await mkdir(outDir, { recursive: true });

for (const mockup of mockups) {
  const dest = resolve(outDir, mockup.filename);
  await writeFile(dest, mockup.svg, 'utf8');
  console.log(`Wrote ${dest}`);
}
