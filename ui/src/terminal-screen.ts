import {
  createSurface, graphemeClusterWidth, graphemeWidth, segmentGraphemes, wrapToWidth, type Surface,
} from "@flyingrobots/bijou";
import type { Field } from "./terminal-fields.js";
import type { HostAction } from "./scene.js";
import type { Frame } from "./frame.js";

export interface TerminalTarget extends HostAction {
  readonly x: number;
  readonly y: number;
  readonly width: number;
}

export interface TerminalScreen {
  readonly surface: Surface;
  readonly targets: readonly TerminalTarget[];
  readonly text: string;
  readonly transcript: string;
}

interface Line {
  readonly text: string;
  readonly action?: HostAction | undefined;
  readonly current?: boolean;
}

function body(fields: readonly Field[], width: number, choice: number, layer: string): Line[] {
  const lines: Line[] = [];
  let index = 0;
  for (const field of fields) {
    const currentChoice = field.id.startsWith("choice:") && index++ === choice;
    const prefix = currentChoice ? "> " : "";
    const source = field.source && layer === "help" ? "  [" + field.source + "]" : "";
    const unavailable = field.id.startsWith("finding:") && !field.action ? "  [no captured task]" : "";
    const text = prefix + field.text + source + unavailable;
    const chunks = layer === "list" ? [text] : wrapToWidth(text, width);
    chunks.forEach((chunk, i) => lines.push({
      text: chunk, action: field.action, current: i === 0 && (field.current || currentChoice),
    }));
  }
  return lines;
}

function pane(field: Field): string {
  if (field.id === "empty" || field.id.startsWith("heading:") || field.id.startsWith("issue:")) return "list";
  if (field.group === "workspace" || field.group === "footer") return "chrome";
  if (field.group === "help" || field.group === "diagnostics" || field.group === "palette") return field.group;
  return "viewport";
}

export function paint(frame: Frame, fields: readonly Field[], width: number, depth: number, choice: number, scroll: number) {
  // A resize can report zero or an implausibly large window. Keep the
  // display allocation bounded independently of the source rectangle.
  const columns = Math.max(1, Math.min(512, Math.trunc(width) || 1));
  const rows = Math.max(1, Math.min(256, Math.trunc(depth) || 1));
  const surface = createSurface(columns, rows);
  const targets: TerminalTarget[] = [];
  const overlay = frame.overlays.at(-1)?.kind;
  const focus = overlay ?? frame.panes[frame.view];
  const wide = columns >= 80 && !overlay;
  const height = Math.max(1, rows - 5);
  const value = (id: string) => fields.find(field => field.id === id)?.text ?? "";
  const transcript = fields.map(field => field.text).join("\n");

  function draw(x: number, y: number, width: number, { text, action }: Line) {
    if (y < 0 || y >= rows) return;
    const clipped = graphemeWidth(text) > width;
    let used = 0;
    for (const char of segmentGraphemes(text)) {
      const cells = graphemeClusterWidth(char);
      if (!cells) continue;
      if (used + cells > width - Number(clipped)) break;
      surface.set(x + used++, y, { char });
      for (let i = 1; i < cells; i++) surface.set(x + used++, y, { char: "" });
    }
    if (clipped) surface.set(x + used, y, { char: "…" });
    if (action && used) targets.push({ ...action, x, y, width: used });
  }

  const scope = value("scope");
  draw(0, 0, columns, { text: scope });
  const quit = overlay === "palette" ? "^C quit" : "q quit";
  draw(0, 1, columns, { text: value("focus") });
  if (columns >= graphemeWidth(value("focus")) + quit.length + 1) {
    draw(columns - quit.length, 1, quit.length, { text: quit });
  }
  let offset = 0;
  function panel(layer: string, title: string, x: number, width: number) {
    const entries = fields.filter(field => pane(field) === layer);
    const lines = body(entries, width, choice, layer);
    if (layer === "viewport" && graphemeWidth(scope) > columns) {
      lines.push(...wrapToWidth(scope, width).map(text => ({ text })));
    }
    const max = Math.max(0, lines.length - height);
    const index = lines.findIndex(line => line.current);
    const anchor = Math.max(0, index - (layer === "diagnostics" ? 0 : 1));
    const first = Math.min(max, anchor + (layer === "list" ? 0 : scroll));
    if (layer !== "list") offset = Math.max(0, first - anchor);
    const progress = max ? "  " + (first + 1) + "–" + (first + height) + "/" + lines.length : "";
    const heading = (focus === layer ? "● " : "  ") + title + progress + " ";
    draw(x, 2, width, { text: heading + "─".repeat(Math.max(0, width - graphemeWidth(heading))) });
    lines.slice(first, first + height).forEach((line, i) => draw(x, i + 3, width, line));
  }

  if (overlay) {
    const covered = frame.overlays.at(-2)?.kind ?? frame.panes[frame.view];
    const title = overlay === "help" ? "Help · " + covered : overlay === "diagnostics" ? "Diagnostics" : "Palette";
    panel(overlay, title, 0, columns);
  } else if (wide) {
    const split = Math.floor(columns * 0.46);
    panel("list", "Tasks", 0, split - 1);
    for (let i = 2; i < rows - 2; i++) draw(split, i, 1, { text: "│" });
    panel("viewport", "Inspector", split + 2, columns - split - 2);
  } else {
    panel(focus, focus === "list" ? "Tasks" : "Inspector", 0, columns);
  }

  const navigation = overlay === "palette" ? "↑↓ choose  enter select"
    : overlay ? "j/k move  PgUp/PgDn" : "j/k tasks  h/l panes";
  const full = overlay ? navigation : navigation + "  PgUp/PgDn";
  draw(0, rows - 2, columns, { text: full.length <= columns ? full : navigation });
  const hints = fields.filter(field => field.keys.length);
  const compact = graphemeWidth(hints.map(field => field.text).join("  ")) > columns;
  let x = 0;
  for (const { text, keys, action } of hints) {
    if (x >= columns) break;
    const label = compact ? keys.join("/") : text;
    draw(x, rows - 1, columns - x, { text: label, action });
    x += graphemeWidth(label) + 2;
  }
  // A wide glyph's continuation cell contributes zero characters.
  const text = Array.from({ length: rows }, (_, y) =>
    surface.getRow(y).map(cell => cell.char).join("").trimEnd()).join("\n");
  return { screen: { surface, targets, text, transcript }, offset, height };
}
