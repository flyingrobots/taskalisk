import { colorHex, type Cell, type ColorRef, type Surface } from '@flyingrobots/bijou';

export interface SurfaceSvgOptions {
  /** Monospace cell width in SVG user units. Defaults to 8.4. */
  readonly cellWidth?: number;
  /** Monospace cell height in SVG user units. Defaults to 18. */
  readonly cellHeight?: number;
  /** Outer padding in SVG user units. Defaults to 12. */
  readonly padding?: number;
  /** Default terminal background hex color. Defaults to '#0d1117'. */
  readonly defaultBg?: string;
  /** Default terminal foreground hex color. Defaults to '#e6edf3'. */
  readonly defaultFg?: string;
  /** Optional accessible title element inside the SVG. */
  readonly title?: string;
}

const DEFAULT_CELL_WIDTH = 8.4;
const DEFAULT_CELL_HEIGHT = 18;
const DEFAULT_PADDING = 12;
const DEFAULT_BG = '#0d1117';
const DEFAULT_FG = '#e6edf3';
const FONT_FAMILY =
  'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace';

function escapeXml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

function rgbTupleToHex(rgb: readonly [number, number, number]): string {
  const [r, g, b] = rgb;
  const clamp = (n: number): string =>
    Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, '0');
  return `#${clamp(r)}${clamp(g)}${clamp(b)}`;
}

function resolveHexColor(
  rgb: readonly [number, number, number] | undefined,
  ref: ColorRef | undefined,
  fallback: string,
): string {
  if (rgb !== undefined) {
    return rgbTupleToHex(rgb);
  }
  if (ref !== undefined) {
    return colorHex(ref) ?? fallback;
  }
  return fallback;
}

function resolveCellColors(
  cell: Cell,
  defaultFg: string,
  defaultBg: string,
): { readonly fg: string; readonly bg: string } {
  const rawFg = resolveHexColor(cell.fgRGB, cell.fg, defaultFg);
  const rawBg = resolveHexColor(cell.bgRGB, cell.bg, defaultBg);
  const isInverse = cell.modifiers?.includes('inverse') ?? false;
  return isInverse ? { fg: rawBg, bg: rawFg } : { fg: rawFg, bg: rawBg };
}

/**
 * Render a Bijou `Surface` cell grid into a self-contained SVG document.
 */
export function surfaceToSvg(
  surface: Surface,
  options: SurfaceSvgOptions = {},
): string {
  const cellWidth = options.cellWidth ?? DEFAULT_CELL_WIDTH;
  const cellHeight = options.cellHeight ?? DEFAULT_CELL_HEIGHT;
  const padding = options.padding ?? DEFAULT_PADDING;
  const defaultBg = options.defaultBg ?? DEFAULT_BG;
  const defaultFg = options.defaultFg ?? DEFAULT_FG;

  const contentWidth = surface.width * cellWidth;
  const contentHeight = surface.height * cellHeight;
  const totalWidth = Math.ceil(contentWidth + padding * 2);
  const totalHeight = Math.ceil(contentHeight + padding * 2);

  const bgRects: string[] = [];
  const textNodes: string[] = [];

  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      if (cell.empty === true) {
        continue;
      }

      const { fg, bg } = resolveCellColors(cell, defaultFg, defaultBg);
      const px = (padding + x * cellWidth).toFixed(2);
      const py = (padding + y * cellHeight).toFixed(2);

      if (bg !== defaultBg) {
        bgRects.push(
          `  <rect x="${px}" y="${py}" width="${cellWidth.toFixed(2)}" height="${cellHeight.toFixed(2)}" fill="${bg}" />`,
        );
      }

      const ch = cell.char;
      if (ch === '' || ch === ' ') {
        continue;
      }

      const modifiers = cell.modifiers ?? [];
      const attrs: string[] = [
        `x="${px}"`,
        `y="${(padding + y * cellHeight + cellHeight * 0.78).toFixed(2)}"`,
        `fill="${fg}"`,
      ];
      if (modifiers.includes('bold')) {
        attrs.push('font-weight="700"');
      }
      if (modifiers.includes('italic')) {
        attrs.push('font-style="italic"');
      }
      if (modifiers.includes('dim')) {
        attrs.push('fill-opacity="0.6"');
      }
      if (modifiers.includes('underline')) {
        attrs.push('text-decoration="underline"');
      }

      textNodes.push(`  <text ${attrs.join(' ')}>${escapeXml(ch)}</text>`);
    }
  }

  const lines: string[] = [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${String(totalWidth)} ${String(totalHeight)}" width="${String(totalWidth)}" height="${String(totalHeight)}" role="img">`,
  ];
  if (options.title !== undefined) {
    lines.push(`  <title>${escapeXml(options.title)}</title>`);
  }
  lines.push(
    `  <rect x="0.5" y="0.5" width="${String(totalWidth - 1)}" height="${String(totalHeight - 1)}" rx="8" fill="${defaultBg}" stroke="#30363d" />`,
  );
  lines.push(...bgRects);
  lines.push(
    `  <g font-family="${escapeXml(FONT_FAMILY)}" font-size="14" xml:space="preserve">`,
  );
  lines.push(...textNodes);
  lines.push('  </g>');
  lines.push('</svg>');
  return `${lines.join('\n')}\n`;
}
