import { describe, expect, it } from 'vitest';
import { surfaceToString } from '@flyingrobots/bijou';
import { createTestContext } from '@flyingrobots/bijou/adapters/test';
import { createTaskaliskApp, renderCenteredTitleSurface } from './app.js';

function surfaceLines(surface: ReturnType<typeof renderCenteredTitleSurface>): string[] {
  const ctx = createTestContext();
  return surfaceToString(surface, ctx.style).split('\n');
}

describe('renderCenteredTitleSurface', () => {
  it('centers Taskalisk horizontally and vertically inside the pane', () => {
    const surface = renderCenteredTitleSurface('Taskalisk', 40, 11);
    const lines = surfaceLines(surface);

    expect(lines).toHaveLength(11);
    // Row 5 = floor((11 - 1) / 2); column 15 = floor((40 - 9) / 2)
    expect(lines[5]?.slice(15, 24)).toBe('Taskalisk');
    expect(lines[5]?.trim()).toBe('Taskalisk');

    for (let row = 0; row < lines.length; row += 1) {
      if (row !== 5) {
        expect(lines[row]?.trim()).toBe('');
      }
    }
  });

  it('returns an empty surface when width or height is non-positive', () => {
    expect(renderCenteredTitleSurface('Taskalisk', 0, 10)).toMatchObject({ width: 0, height: 0 });
    expect(renderCenteredTitleSurface('Taskalisk', 10, 0)).toMatchObject({ width: 0, height: 0 });
  });
});

describe('createTaskaliskApp', () => {
  it('renders the Taskalisk framed shell with centered title on init', () => {
    const ctx = createTestContext({ runtime: { columns: 80, rows: 24 } });
    const app = createTaskaliskApp(ctx);
    const [initialModel] = app.init();
    const [resizedModel] = app.update({ type: 'resize', columns: 80, rows: 24 }, initialModel);
    const view = app.view(resizedModel);

    if (typeof view === 'string' || !('cells' in view)) {
      throw new Error('Expected framed app view to return a Surface');
    }
    const rendered = surfaceToString(view, ctx.style);
    expect(rendered).toContain('Taskalisk');
    expect(rendered).toContain('Taskalisk ready');
  });
});
