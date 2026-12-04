import { describe, expect, it } from 'vitest';
import { createSurface } from '@flyingrobots/bijou';
import { createTestContext } from '@flyingrobots/bijou/adapters/test';
import { createTaskaliskApp } from './app.js';
import { generateRfcMockups } from './rfc-mockups.js';
import { surfaceToSvg } from './surface-svg.js';

describe('surfaceToSvg', () => {
  it('renders cell characters, colors, and modifiers to valid SVG', () => {
    const surface = createSurface(4, 2);
    surface.set(0, 0, {
      char: '<',
      fgRGB: [255, 0, 128],
      bgRGB: [10, 20, 30],
      modifiers: ['bold'],
      empty: false,
    });
    surface.set(1, 0, {
      char: 'A',
      fgRGB: [200, 200, 200],
      bgRGB: [0, 0, 0],
      modifiers: ['inverse'],
      empty: false,
    });

    const svg = surfaceToSvg(surface, { title: 'Test Surface' });
    expect(svg).toContain('<title>Test Surface</title>');
    expect(svg).toContain('&lt;');
    expect(svg).toContain('fill="#ff0080"');
    expect(svg).toContain('fill="#0a141e"');
    expect(svg).toContain('font-weight="700"');
    // Inverse swaps fg and bg
    expect(svg).toContain('fill="#000000"');
    expect(svg).toContain('fill="#c8c8c8"');
  });

  it('renders the live Taskalisk Bijou app surface into SVG', () => {
    const ctx = createTestContext({
      mode: 'interactive',
      colorScheme: 'dark',
      runtime: { columns: 80, rows: 24 },
    });
    const app = createTaskaliskApp(ctx);
    const [initialModel] = app.init();
    const [resizedModel] = app.update({ type: 'resize', columns: 80, rows: 24 }, initialModel);
    const view = app.view(resizedModel);

    if (typeof view === 'string' || !('cells' in view)) {
      throw new Error('Expected framed app view to return a Surface');
    }

    const svg = surfaceToSvg(view, { title: 'Taskalisk Splash' });
    expect(svg.startsWith('<svg ')).toBe(true);
    expect(svg).toContain('>T</text>');
    expect(svg).toContain('>k</text>');
  });

  it('generates all 7 RFC screen mockups from real Bijou Surfaces', () => {
    const ctx = createTestContext({
      mode: 'interactive',
      colorScheme: 'dark',
      runtime: { columns: 92, rows: 26 },
    });
    const mockups = generateRfcMockups(ctx);
    expect(mockups).toHaveLength(7);
    for (const mockup of mockups) {
      expect(mockup.svg).toContain('<svg ');
      expect(mockup.svg).toContain('</svg>');
    }
  });
});
