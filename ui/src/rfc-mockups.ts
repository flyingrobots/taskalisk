import {
  alertSurface,
  badge,
  boxSurface,
  createSurface,
  separatorSurface,
  stringToSurface,
  tableSurface,
  type BijouContext,
  type Surface,
} from '@flyingrobots/bijou';
import { createSplitPaneState, type FramedApp } from '@flyingrobots/bijou-tui';
import {
  createTuiAppSkeleton,
  type SkeletonMsg,
  type SkeletonPageModel,
  type SkeletonTab,
} from '@flyingrobots/bijou-tui-app';
import { createTaskaliskApp } from './app.js';
import { surfaceToSvg } from './surface-svg.js';

export interface MockupArtifact {
  readonly filename: string;
  readonly title: string;
  readonly svg: string;
}

const COLS = 92;
const ROWS = 26;

function extractSurface(
  app: FramedApp<SkeletonPageModel, SkeletonMsg>,
): Surface {
  const [initialModel] = app.init();
  const [resizedModel] = app.update(
    { type: 'resize', columns: COLS, rows: ROWS },
    initialModel,
  );
  const view = app.view(resizedModel);
  if (typeof view === 'string' || !('cells' in view)) {
    throw new Error('Expected framed app view to return a Surface');
  }
  return view;
}

function buildTabs(
  activeId: string,
  activeTab: SkeletonTab,
): readonly SkeletonTab[] {
  const placeholders: readonly { readonly id: string; readonly title: string }[] = [
    { id: 'frontier', title: 'Frontier' },
    { id: 'board', title: 'Board' },
    { id: 'dag', title: 'DAG' },
    { id: 'doctor', title: 'Doctor' },
    { id: 'bundles', title: 'Bundles' },
  ];
  return placeholders.map((tab) =>
    tab.id === activeId ? activeTab : { id: tab.id, title: tab.title },
  );
}

function renderFrontierPaneLeft(width: number, height: number, ctx: BijouContext): Surface {
  const s = createSurface(Math.max(10, width - 4), Math.max(4, height - 2));
  const items: readonly { readonly id: string; readonly label: string; readonly batch: string; readonly variant: 'success' | 'info' }[] = [
    { id: '#191', label: 'Claim authority', batch: 'B1', variant: 'success' },
    { id: '#192', label: 'Reserve leases', batch: 'B1', variant: 'success' },
    { id: '#196', label: 'Same-host claim', batch: 'B2', variant: 'info' },
    { id: '#197', label: 'Explain holds', batch: 'B2', variant: 'info' },
  ];

  let y = 1;
  for (let i = 0; i < items.length; i += 1) {
    const item = items[i];
    if (item === undefined || y + 1 >= height) break;
    const prefix = i === 0 ? '> ' : '  ';
    s.blit(stringToSurface(`${prefix}${item.id} ${item.label}`, width, 1), 1, y);
    const b = badge(item.batch, { variant: item.variant, ctx });
    s.blit(b, 3, y + 1);
    s.blit(stringToSurface('ready', 6, 1), 4 + b.width + 1, y + 1);
    y += 3;
  }

  return boxSurface(s, {
    width,
    title: 'Ranked Frontier (4)',
    ctx,
  });
}

function renderFrontierPaneRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(stringToSurface('#191 Define the task-claim authority', innerW, 1), 0, 0);
  const bType = badge('decision', { variant: 'accent', ctx });
  const bSize = badge('4h', { variant: 'info', ctx });
  const bReady = badge('Q2 dispatchable', { variant: 'success', ctx });
  s.blit(bType, 0, 2);
  s.blit(bSize, bType.width + 1, 2);
  s.blit(bReady, bType.width + bSize.width + 2, 2);
  s.blit(separatorSurface({ label: 'Resources & Lock Args', width: innerW, ctx }), 0, 4);
  s.blit(stringToSurface('Holds:     (none)', innerW, 1), 0, 5);
  s.blit(stringToSurface('Meters:    cargo-build*1', innerW, 1), 0, 6);
  s.blit(stringToSurface('Lock args: --sem cargo-build', innerW, 1), 0, 7);
  s.blit(separatorSurface({ label: 'Pull Requests & Branches', width: innerW, ctx }), 0, 9);
  s.blit(stringToSurface('Linked PRs:           (none)', innerW, 1), 0, 10);
  s.blit(stringToSurface('Recoverable branches: (none)', innerW, 1), 0, 11);
  s.blit(stringToSurface('Next: press [b] to preview batch B1 or [e] to edit edge', innerW, 1), 0, 13);

  return boxSurface(s, {
    width,
    title: 'Selected Issue',
    ctx,
  });
}

function renderBoardColumn(
  title: string,
  cards: readonly string[],
  variant: 'muted' | 'success' | 'info' | 'warning' | 'primary',
  width: number,
  height: number,
  ctx: BijouContext,
): Surface {
  const innerW = Math.max(10, width - 4);
  const s = createSurface(innerW, Math.max(4, height - 2));
  s.blit(badge(`${title} (${String(cards.length)})`, { variant, ctx }), 0, 0);
  let y = 2;
  for (const card of cards) {
    if (y >= s.height) break;
    s.blit(stringToSurface(card, innerW, 1), 0, y);
    y += 2;
  }
  return boxSurface(s, { width, ctx });
}

function renderDagLeft(width: number, height: number, ctx: BijouContext): Surface {
  const lines = [
    'v #191 Define claim authority',
    '  +-- #192 Reserve task leases',
    '  |   +-- #194 Gate task writes',
    '  |   +-- #196 Same-host claims',
    '  +-- #198 Store task claims',
    '      +-- #200 Verify multi-host',
    'v #10 Task lifecycle [In Flight]',
    '  +-- #15 Resume stalled tasks',
    '  +-- #9 Executor preflight',
    '      +-- (ext) locks#126 [closed]',
  ];
  const dagContent = createSurface(Math.max(20, width - 4), Math.max(4, height - 2));
  lines.forEach((line, idx) => {
    if (idx < dagContent.height) {
      dagContent.blit(stringToSurface(line, dagContent.width, 1), 0, idx);
    }
  });
  return boxSurface(dagContent, {
    width,
    title: 'Reduced DAG (27 nodes, 31 edges)',
    ctx,
  });
}

function renderDagRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(stringToSurface('Selected: flyingrobots/taskalisk#191', innerW, 1), 0, 0);
  s.blit(separatorSurface({ label: 'Upstream Blockers', width: innerW, ctx }), 0, 2);
  s.blit(stringToSurface('(none -- root of frontier)', innerW, 1), 0, 3);
  s.blit(separatorSurface({ label: 'Downstream Dependents (4)', width: innerW, ctx }), 0, 5);
  s.blit(stringToSurface('-> #192 Reserve task leases [open]', innerW, 1), 0, 6);
  s.blit(stringToSurface('-> #198 Store task claims [open]', innerW, 1), 0, 7);
  s.blit(stringToSurface('-> #194 Gate task writes [open]', innerW, 1), 0, 8);
  s.blit(stringToSurface('-> #196 Same-host claims [open]', innerW, 1), 0, 9);
  s.blit(separatorSurface({ label: 'Display Options', width: innerW, ctx }), 0, 11);
  s.blit(stringToSurface('Transitive edges hidden: 3 (press x)', innerW, 1), 0, 12);

  return boxSurface(s, {
    width,
    title: 'Neighborhood',
    ctx,
  });
}

function renderDoctorLeft(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(8, height - 2));
  const errBadge = badge('ERR', { variant: 'error', ctx });
  const wrnBadge = badge('WRN', { variant: 'warning', ctx });

  s.blit(errBadge, 0, 1);
  s.blit(stringToSurface('> #210 Fork issue', innerW - errBadge.width - 1, 1), errBadge.width + 1, 1);
  s.blit(stringToSurface('  issue.untrusted', innerW, 1), 0, 2);

  s.blit(wrnBadge, 0, 4);
  s.blit(stringToSurface('  #189 Phase resources', innerW - wrnBadge.width - 1, 1), wrnBadge.width + 1, 4);
  s.blit(stringToSurface('  frontmatter.size_missing', innerW, 1), 0, 5);

  s.blit(wrnBadge, 0, 7);
  s.blit(stringToSurface('  #42 Doctor checks', innerW - wrnBadge.width - 1, 1), wrnBadge.width + 1, 7);
  s.blit(stringToSurface('  ref.transferred_hint', innerW, 1), 0, 8);

  return boxSurface(s, {
    width,
    title: 'Findings (1 err, 2 wrn)',
    ctx,
  });
}

function renderDoctorRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(
    alertSurface('issue.untrusted: author "external-user" not in allowlist', {
      variant: 'error',
      ctx,
    }),
    0,
    0,
  );
  s.blit(stringToSurface('Issue:  flyingrobots/taskalisk#210', innerW, 1), 0, 4);
  s.blit(separatorSurface({ label: 'Impact', width: innerW, ctx }), 0, 6);
  s.blit(stringToSurface('Excluded from compiled DAG and Frontier.', innerW, 1), 0, 7);
  s.blit(stringToSurface('No edges from #210 are trusted.', innerW, 1), 0, 8);
  s.blit(separatorSurface({ label: 'Remediation', width: innerW, ctx }), 0, 10);
  s.blit(stringToSurface('Review issue body manually before trusting or closing.', innerW, 1), 0, 11);

  return boxSurface(s, {
    width,
    title: 'Finding Detail',
    ctx,
  });
}

function renderBundlesLeft(width: number, height: number, ctx: BijouContext): Surface {
  const lines = [
    '> .parley/bundles/2026-12-03T1510/bundle.json',
    '    27 issues | observation bundle',
    '',
    '  .parley/evals/2026-12-03T1510/evaluation.json',
    '    25 issues | evaluation record',
    '',
    '  .parley/receipts/receipt-191-edit.jsonl',
    '    edge_edit | 2026-12-03',
  ];
  const bundlesContent = createSurface(Math.max(20, width - 4), Math.max(4, height - 2));
  lines.forEach((line, idx) => {
    if (idx < bundlesContent.height) {
      bundlesContent.blit(stringToSurface(line, bundlesContent.width, 1), 0, idx);
    }
  });
  return boxSurface(bundlesContent, {
    width,
    title: 'Artifacts (.parley/)',
    ctx,
  });
}

function renderBundlesRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(24, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(badge('OFFLINE REPLAY', { variant: 'info', ctx }), 0, 0);
  s.blit(stringToSurface('bundle.json (titles omitted)', innerW - 18, 1), 16, 0);
  const tbl = tableSurface({
    columns: [
      { header: 'Order' },
      { header: 'Issue' },
      { header: 'Est' },
      { header: 'Remaining' },
    ],
    rows: [
      ['1', '#191 Claim authority', '4h', '12h'],
      ['2', '#192 Reserve leases', '6h', '6h'],
      ['3', '#196 Same-host claim', '3h', '3h'],
      ['4', '#193 Stop run [OVER]', '5h', '-2h'],
    ],
    ctx,
  });
  s.blit(tbl, 0, 2);

  return boxSurface(s, {
    width,
    title: 'Budget Plan (capacity=16h)',
    ctx,
  });
}

/**
 * Generate SVG mockups for all 7 RFC 0008 screens using real Bijou Surfaces.
 */
export function generateRfcMockups(ctx: BijouContext): readonly MockupArtifact[] {
  const splashSurface = extractSurface(createTaskaliskApp(ctx));

  const frontierSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — flyingrobots/taskalisk (27 open, 4 frontier, batch=2)',
      tabs: buildTabs('frontier', {
        id: 'frontier',
        title: 'Frontier',
        layout: () => ({
          kind: 'split',
          splitId: 'frontier-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.36 }),
          paneA: {
            kind: 'pane',
            paneId: 'frontier-list',
            render: (w, h) => renderFrontierPaneLeft(w, h, ctx),
          },
          paneB: {
            kind: 'pane',
            paneId: 'frontier-detail',
            render: (w, h) => renderFrontierPaneRight(w, h, ctx),
          },
        }),
      }),
      defaultTabId: 'frontier',
      keyLegend: 'j/k select | [ ] tabs | b batch | e edit edge | o inspector | q quit',
      statusMessage: 'Frontier ready (4 dispatchable, 0 doctor errors)',
    }),
  );

  const boardSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Board: #144 Rust cutover (8-column adopted partition)',
      tabs: buildTabs('board', {
        id: 'board',
        title: 'Board',
        layout: () => ({
          kind: 'grid',
          gridId: 'board-grid',
          columns: ['1fr', '1fr', '1fr', '1fr'],
          rows: ['1fr', '1fr'],
          areas: ['c1 c2 c3 c4', 'c5 c6 c7 c8'],
          gap: 1,
          cells: {
            c1: {
              kind: 'pane',
              paneId: 'col-done',
              render: (w, h) => renderBoardColumn('Done', ['#175', '#170'], 'primary', w, h, ctx),
            },
            c2: {
              kind: 'pane',
              paneId: 'col-not-planned',
              render: (w, h) => renderBoardColumn('NotPlan', ['#140'], 'muted', w, h, ctx),
            },
            c3: {
              kind: 'pane',
              paneId: 'col-in-review',
              render: (w, h) => renderBoardColumn('InRev', ['#10 [PR]'], 'warning', w, h, ctx),
            },
            c4: {
              kind: 'pane',
              paneId: 'col-active',
              render: (w, h) => renderBoardColumn('Active', ['#201 [L]'], 'info', w, h, ctx),
            },
            c5: {
              kind: 'pane',
              paneId: 'col-parked',
              render: (w, h) => renderBoardColumn('Parked', ['#189'], 'muted', w, h, ctx),
            },
            c6: {
              kind: 'pane',
              paneId: 'col-blocked',
              render: (w, h) => renderBoardColumn('Blocked', ['#193', '#194'], 'muted', w, h, ctx),
            },
            c7: {
              kind: 'pane',
              paneId: 'col-ready',
              render: (w, h) => renderBoardColumn('Ready', ['> #191', '#192'], 'success', w, h, ctx),
            },
            c8: {
              kind: 'pane',
              paneId: 'col-waiting',
              render: (w, h) => renderBoardColumn('Waiting', ['#198'], 'info', w, h, ctx),
            },
          },
        }),
      }),
      defaultTabId: 'board',
      keyLegend: 'h/l column | j/k card | m milestone | enter inspect | o drawer | q quit',
      statusMessage: 'Board: #144 Rust cutover (8 adopted columns, 13 members)',
    }),
  );

  const dagSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Dependency DAG (reduced: 27 nodes, 31 edges)',
      tabs: buildTabs('dag', {
        id: 'dag',
        title: 'DAG',
        layout: () => ({
          kind: 'split',
          splitId: 'dag-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.44 }),
          paneA: {
            kind: 'pane',
            paneId: 'dag-tree',
            render: (w, h) => renderDagLeft(w, h, ctx),
          },
          paneB: {
            kind: 'pane',
            paneId: 'dag-detail',
            render: (w, h) => renderDagRight(w, h, ctx),
          },
        }),
      }),
      defaultTabId: 'dag',
      keyLegend: 'j/k move | space fold | f focus | x transitive | e edit edge | q quit',
      statusMessage: 'DAG focused on #191 (depth 0, unblocks 4 downstream)',
    }),
  );

  const doctorSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Doctor Diagnostics (1 error, 2 warnings, strict=off)',
      tabs: buildTabs('doctor', {
        id: 'doctor',
        title: 'Doctor',
        layout: () => ({
          kind: 'split',
          splitId: 'doctor-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.38 }),
          paneA: {
            kind: 'pane',
            paneId: 'doctor-list',
            render: (w, h) => renderDoctorLeft(w, h, ctx),
          },
          paneB: {
            kind: 'pane',
            paneId: 'doctor-detail',
            render: (w, h) => renderDoctorRight(w, h, ctx),
          },
        }),
      }),
      defaultTabId: 'doctor',
      keyLegend: 'j/k select | s toggle strict | o drawer | enter jump to DAG | r rerun | q quit',
      statusMessage: 'Doctor found 1 error, 2 warnings (strict=off)',
    }),
  );

  const bundlesSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Offline Bundles & Budget Plans (.parley/)',
      tabs: buildTabs('bundles', {
        id: 'bundles',
        title: 'Bundles',
        layout: () => ({
          kind: 'split',
          splitId: 'bundles-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.38 }),
          paneA: {
            kind: 'pane',
            paneId: 'bundles-list',
            render: (w, h) => renderBundlesLeft(w, h, ctx),
          },
          paneB: {
            kind: 'pane',
            paneId: 'bundles-detail',
            render: (w, h) => renderBundlesRight(w, h, ctx),
          },
        }),
      }),
      defaultTabId: 'bundles',
      keyLegend: 'j/k select | enter load into tabs | c compare-plans | b budget-plan | q quit',
      statusMessage: 'Loaded bundle-2026-12-03T1510.json (offline)',
    }),
  );

  // Compose the Propose-then-apply confirmation modal over the Frontier surface
  const modalBase = frontierSurface.clone();
  const modalBody = [
    'Proposal: edge_edit.v2 (backend-bound)',
    'Target:   flyingrobots/taskalisk#192',
    'Diff:     .blocked_by: [#191] -> [#191, #189]',
    'Binding:  sha256:9f4c...a12e (C9 body digest)',
    '',
    '[n/esc] Cancel (default)    [y] Apply proposal',
  ].join('\n');
  const modalBox = boxSurface(modalBody, {
    width: 54,
    title: 'Confirm Edge Edit (Propose, then apply)',
    ctx,
  });
  const mx = Math.max(0, Math.floor((modalBase.width - modalBox.width) / 2));
  const my = Math.max(0, Math.floor((modalBase.height - modalBox.height) / 2));
  modalBase.blit(modalBox, mx, my);

  return [
    {
      filename: '01-splash.svg',
      title: 'Taskalisk UI — Screen 1: Splash and Initial Load',
      svg: surfaceToSvg(splashSurface, { title: 'Taskalisk UI — Splash' }),
    },
    {
      filename: '02-frontier.svg',
      title: 'Taskalisk UI — Screen 2: Frontier Tab',
      svg: surfaceToSvg(frontierSurface, { title: 'Taskalisk UI — Frontier' }),
    },
    {
      filename: '03-board.svg',
      title: 'Taskalisk UI — Screen 3: Board Tab',
      svg: surfaceToSvg(boardSurface, { title: 'Taskalisk UI — Board' }),
    },
    {
      filename: '04-dag.svg',
      title: 'Taskalisk UI — Screen 4: DAG Tab',
      svg: surfaceToSvg(dagSurface, { title: 'Taskalisk UI — DAG' }),
    },
    {
      filename: '05-doctor.svg',
      title: 'Taskalisk UI — Screen 5: Doctor Tab',
      svg: surfaceToSvg(doctorSurface, { title: 'Taskalisk UI — Doctor' }),
    },
    {
      filename: '06-bundles.svg',
      title: 'Taskalisk UI — Screen 6: Bundles Tab',
      svg: surfaceToSvg(bundlesSurface, { title: 'Taskalisk UI — Bundles' }),
    },
    {
      filename: '07-edge-modal.svg',
      title: 'Taskalisk UI — Screen 7: Propose-then-apply Edge Edit Modal',
      svg: surfaceToSvg(modalBase, { title: 'Taskalisk UI — Confirm Edge Edit Modal' }),
    },
  ];
}
