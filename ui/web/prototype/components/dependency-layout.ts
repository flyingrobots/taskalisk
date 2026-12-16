export const cardWidth = 196
export const cardHeight = 96
const gapX = 48
const gapY = 24
const step = cardWidth + gapX
const stride = cardHeight + gapY
const pad = 28

export interface Item {
  readonly id: string
  /** A supplied display column. Items without a column wrap below the linked rows. */
  readonly column: number | null
}
export interface Lane {
  readonly id: string
  readonly label: string
  readonly items: readonly Item[]
}
export interface Edge { readonly from: string; readonly to: string }
interface Point { id: string; lane: string; x: number; y: number }
interface Link { from: Point; to: Point; obstacle: number | undefined }

export function layout(lanes: readonly Lane[], edges: readonly Edge[], wrap = 5) {
  const columns = Number.isSafeInteger(wrap) ? Math.max(1, wrap) : 5
  const points: Point[] = []
  const headers: { id: string; label: string; y: number; count: number }[] = []
  const indexed = new Map<string, Point>()
  const sameRow = new Map<number, number[]>()
  let width = 0
  let y = 12
  for (const lane of lanes) {
    const count = lane.items.length
    if (!count) continue
    headers.push({ id: lane.id, label: lane.label, y, count })
    y += 61
    const used = new Map<number, number>()
    const unique = new Set(lane.items.flatMap(item => item.column === null ? [] : [item.column]))
    const positions = new Map([...unique].sort((a, b) => a - b).map((n, i) => [n, i]))
    let depth = 0
    function place(id: string, x: number, row: number) {
      if (indexed.has(id)) throw new Error("Duplicate item in dependency map")
      const point = { id, lane: lane.id, x: pad + x * step, y: y + row * stride }
      const cells = sameRow.get(point.y) ?? []
      cells.push(point.x)
      sameRow.set(point.y, cells)
      points.push(point)
      indexed.set(id, point)
      depth = Math.max(depth, row + 1)
      width = Math.max(width, point.x + cardWidth + pad)
    }
    const unassigned: Item[] = []
    for (const item of lane.items) {
      const column = item.column === null ? undefined : positions.get(item.column)
      if (column === undefined) unassigned.push(item)
      else {
        const row = used.get(column) ?? 0
        place(item.id, column, row)
        used.set(column, row + 1)
      }
    }
    const start = depth
    unassigned.forEach((item, i) => place(item.id, i % columns, start + Math.floor(i / columns)))
    y += depth * stride + 16
  }
  for (const cells of sameRow.values()) cells.sort((a, b) => a - b)
  const links: Link[] = []
  for (const edge of edges) {
    const from = indexed.get(edge.from)
    const to = indexed.get(edge.to)
    if (!from || !to || from.lane !== to.lane || from.x >= to.x) continue
    const obstacle = sameRow.get(from.y)?.find(x => x > from.x && x < to.x)
    links.push({ from, to, obstacle })
  }
  return { headers, points, links, width, height: y + 48 }
}

interface Cubic {
  x1: number; y1: number; x2: number; y2: number; x: number; y: number
}

function sweep(x: number, y: number, u: number, v: number): Cubic {
  const mid = (x + u) / 2
  return { x1: mid, y1: y, x2: mid, y2: v, x: u, y: v }
}

/** End at the arrow base. The marker projects forward by its full size. */
export function route({ from, to, obstacle }: Link, size: number): Cubic[] {
  const x = from.x + cardWidth
  const y = from.y + cardHeight / 2
  const u = to.x - 5 - size
  const v = to.y + cardHeight / 2
  if (to.x - from.x <= step) return [sweep(x, y, u, v)]
  const gutter = y + (v < y ? -stride : stride) / 2
  const exit = to.x - gapX
  if (obstacle !== undefined) {
    return [sweep(x, y, obstacle, gutter), sweep(obstacle, gutter, exit, gutter), sweep(exit, gutter, u, v)]
  }
  if (y === v) return [sweep(x, y, u, v)]
  // Reflect both coordinates of the join handle to keep the tangent continuous.
  const reach = (u - exit) / 2
  return [
    { x1: (x + exit) / 2, y1: y, x2: exit - reach, y2: y, x: exit, y: gutter },
    { x1: exit + reach, y1: 2 * gutter - y, x2: exit + reach, y2: v, x: u, y: v },
  ]
}
