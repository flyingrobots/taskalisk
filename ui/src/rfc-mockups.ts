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
import { renderCenteredTitleSurface } from './app.js';
import { surfaceToSvg } from './surface-svg.js';

export interface MockupArtifact {
  readonly filename: string;
  readonly title: string;
  readonly svg: string;
}

const COLS = 80;
const ROWS = 24;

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

function renderSplashPane(width: number, height: number): Surface {
  const s = renderCenteredTitleSurface('Taskalisk', width, height);
  const msg = 'Loading live plan...';
  const mx = Math.max(0, Math.floor((width - msg.length) / 2));
  const my = Math.min(height - 1, Math.max(0, Math.floor((height - 1) / 2) + 2));
  if (width >= msg.length && height >= 4) {
    s.blit(stringToSurface(msg, msg.length, 1), mx, my);
  }
  return s;
}

function renderFrontierPaneLeft(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(10, width - 4);
  const s = createSurface(innerW, Math.max(4, height - 2));
  const items: readonly { readonly id: string; readonly label: string; readonly tag: string; readonly variant: 'success' | 'muted' }[] = [
    { id: '#191', label: 'Claim auth', tag: 'Batch', variant: 'success' },
    { id: '#197', label: 'Hold expl', tag: 'Batch', variant: 'success' },
    { id: '#196', label: 'Same-host', tag: 'Skipped', variant: 'muted' },
  ];

  let y = 1;
  for (let i = 0; i < items.length; i += 1) {
    const item = items[i];
    if (item === undefined || y + 1 >= s.height) break;
    const prefix = i === 0 ? '> ' : '  ';
    s.blit(stringToSurface(`${prefix}${item.id} ${item.label}`, innerW, 1), 0, y);
    const b = badge(item.tag, { variant: item.variant, ctx });
    s.blit(b, 2, y + 1);
    s.blit(stringToSurface('ready', 5, 1), 2 + b.width + 1, y + 1);
    y += 3;
  }

  return boxSurface(s, {
    width,
    title: 'Frontier (3)',
    ctx,
  });
}

function renderFrontierPaneRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(stringToSurface('#191 Define the task-claim authority', innerW, 1), 0, 0);
  const bType = badge('decision', { variant: 'accent', ctx });
  const bSize = badge('4h', { variant: 'info', ctx });
  const bReady = badge('Q2 ready', { variant: 'success', ctx });
  s.blit(bType, 0, 2);
  s.blit(bSize, bType.width + 1, 2);
  s.blit(bReady, bType.width + bSize.width + 2, 2);
  s.blit(separatorSurface({ label: 'Resources & Lock Args', width: innerW, ctx }), 0, 4);
  s.blit(stringToSurface('Holds: (none)   Meters: cargo-build*1', innerW, 1), 0, 5);
  s.blit(stringToSurface('Member lock_args: --sem cargo-build', innerW, 1), 0, 6);
  s.blit(separatorSurface({ label: 'PRs & Branches', width: innerW, ctx }), 0, 8);
  s.blit(stringToSurface('Linked PRs: (none)', innerW, 1), 0, 9);
  s.blit(stringToSurface('Branches:   (none in home checkout)', innerW, 1), 0, 10);
  s.blit(stringToSurface('Press [b] batch preview or [e] propose', innerW, 1), 0, 12);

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
  const innerW = Math.max(8, width - 4);
  const s = createSurface(innerW, Math.max(4, height - 2));
  s.blit(badge(`${title} (${String(cards.length)})`, { variant, ctx }), 0, 0);
  let y = 2;
  for (const card of cards) {
    if (y >= s.height) break;
    s.blit(stringToSurface(card, innerW, 1), 0, y);
    y += 1;
  }
  return boxSurface(s, { width, ctx });
}

function renderDagLeft(width: number, height: number, ctx: BijouContext): Surface {
  const lines = [
    'v #191 Claim authority',
    '  +-- #192 Reserve leases',
    '  |   +-- #194 Gate writes',
    '  +-- #198 Store claims',
    '      +-- #200 Verify host',
    'v #10 Lifecycle [InRev]',
    '  +-- #15 Resume stalled',
    '  +-- #9 Preflight',
    '  (p) #126 [closed]',
  ];
  const dagContent = createSurface(Math.max(18, width - 4), Math.max(4, height - 2));
  lines.forEach((line, idx) => {
    if (idx < dagContent.height) {
      dagContent.blit(stringToSurface(line, dagContent.width, 1), 0, idx);
    }
  });
  return boxSurface(dagContent, {
    width,
    title: 'Reduced DAG (33n, 25e)',
    ctx,
  });
}

function renderDagRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(20, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(stringToSurface('Selected: flyingrobots/taskalisk#191', innerW, 1), 0, 0);
  s.blit(separatorSurface({ label: 'Upstream Blockers', width: innerW, ctx }), 0, 2);
  s.blit(stringToSurface('(none -- root of frontier)', innerW, 1), 0, 3);
  s.blit(separatorSurface({ label: 'Reachable Descendants (4)', width: innerW, ctx }), 0, 5);
  s.blit(stringToSurface('-> #192 Reserve leases [open]', innerW, 1), 0, 6);
  s.blit(stringToSurface('-> #198 Store claims [open]', innerW, 1), 0, 7);
  s.blit(stringToSurface('-> #194 Gate writes (indirect)', innerW, 1), 0, 8);
  s.blit(stringToSurface('-> #200 Verify host (indirect)', innerW, 1), 0, 9);
  s.blit(separatorSurface({ label: 'Graph Metrics', width: innerW, ctx }), 0, 11);
  s.blit(stringToSurface('Removed transitive edges: 3', innerW, 1), 0, 12);

  return boxSurface(s, {
    width,
    title: 'Neighborhood',
    ctx,
  });
}

function renderDoctorLeft(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(16, width - 4);
  const s = createSurface(innerW, Math.max(8, height - 2));
  const errBadge = badge('ERR', { variant: 'error', ctx });
  const wrnBadge = badge('WRN', { variant: 'warning', ctx });

  s.blit(wrnBadge, 0, 1);
  s.blit(stringToSurface('> #210 [excluded]', innerW - wrnBadge.width - 1, 1), wrnBadge.width + 1, 1);
  s.blit(stringToSurface('  taskalisk.untrusted-author', innerW, 1), 0, 2);

  s.blit(wrnBadge, 0, 4);
  s.blit(stringToSurface('  #189', innerW - wrnBadge.width - 1, 1), wrnBadge.width + 1, 4);
  s.blit(stringToSurface('  taskalisk.estimate-missing', innerW, 1), 0, 5);

  s.blit(errBadge, 0, 7);
  s.blit(stringToSurface('  #42', innerW - errBadge.width - 1, 1), errBadge.width + 1, 7);
  s.blit(stringToSurface('  profile.D5', innerW, 1), 0, 8);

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
    alertSurface('untrusted-author: not in allowlist', {
      variant: 'warning',
      ctx,
    }),
    0,
    0,
  );
  s.blit(stringToSurface('Subject: flyingrobots/taskalisk#210', innerW, 1), 0, 4);
  s.blit(separatorSurface({ label: 'Impact (C3)', width: innerW, ctx }), 0, 6);
  s.blit(stringToSurface('Excluded from compiled DAG & Frontier.', innerW, 1), 0, 7);
  s.blit(stringToSurface('Jump to DAG disabled (no graph node).', innerW, 1), 0, 8);
  s.blit(separatorSurface({ label: 'Remediation', width: innerW, ctx }), 0, 10);
  s.blit(stringToSurface('Review issue body manually before trust.', innerW, 1), 0, 11);

  return boxSurface(s, {
    width,
    title: 'Finding Detail',
    ctx,
  });
}

function renderBundlesLeft(width: number, height: number, ctx: BijouContext): Surface {
  const lines = [
    '> 01M8Z/bundle.json',
    '    33 nodes | bundle',
    '',
    '  01M8Z/evaluation.json',
    '    33 nodes | evaluation',
    '',
    '  01M8Z.jsonl',
    '    plan | 2026-12-03',
  ];
  const bundlesContent = createSurface(Math.max(18, width - 4), Math.max(4, height - 2));
  lines.forEach((line, idx) => {
    if (idx < bundlesContent.height) {
      bundlesContent.blit(stringToSurface(line, bundlesContent.width, 1), 0, idx);
    }
  });
  return boxSurface(bundlesContent, {
    width,
    title: '.parley/receipts/',
    ctx,
  });
}

function renderBundlesRight(width: number, height: number, ctx: BijouContext): Surface {
  const innerW = Math.max(24, width - 4);
  const s = createSurface(innerW, Math.max(10, height - 2));
  s.blit(badge('OFFLINE REPLAY', { variant: 'info', ctx }), 0, 0);
  s.blit(stringToSurface('titles omitted', 14, 1), 16, 0);
  const tbl = tableSurface({
    columns: [
      { header: 'Step' },
      { header: 'Delta' },
      { header: 'Used' },
      { header: 'Headroom' },
    ],
    rows: [
      ['Baseline', '0', '95', '5'],
      ['1. #191', '-20', '75', '25'],
      ['2. #197', '+15', '90', '10'],
      ['Rev #197', '+15', '110', 'OVER'],
    ],
    ctx,
  });
  s.blit(tbl, 0, 2);

  return boxSurface(s, {
    width,
    title: 'Budget: ci-runtime-mb (cap=100)',
    ctx,
  });
}

/**
 * Generate 80x24 SVG mockups for all 7 RFC 0008 screens using real Bijou Surfaces.
 */
export function generateRfcMockups(ctx: BijouContext): readonly MockupArtifact[] {
  const splashSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk',
      tabs: buildTabs('frontier', {
        id: 'frontier',
        title: 'Frontier',
        render: (w, h) => renderSplashPane(w, h),
      }),
      defaultTabId: 'frontier',
      keyLegend: '[ ] pages | l load bundle | r retry | q quit',
      statusMessage: 'Taskalisk loading (plan --repo .)',
    }),
  );

  const frontierSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — flyingrobots/taskalisk (33 open nodes, 3 frontier, 2 batch)',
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
      keyLegend: 'j/k select | [ ] tabs | b batch | e propose | o inspector | q quit',
      statusMessage: 'Frontier ready (3 frontier, 2 in batch; Doctor not run)',
    }),
  );

  const boardSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Board: #144 Rust cutover (8 adopted columns)',
      tabs: buildTabs('board', {
        id: 'board',
        title: 'Board',
        layout: () => ({
          kind: 'grid',
          gridId: 'board-grid',
          columns: ['1fr', '1fr', '1fr', '1fr'],
          rows: ['1fr', '1fr'],
          areas: ['c1 c2 c3 c4', 'c5 c6 c7 c8'],
          gap: 0,
          cells: {
            c1: {
              kind: 'pane',
              paneId: 'col-done',
              render: (w, h) => renderBoardColumn('Done', ['#175', '#170'], 'primary', w, h, ctx),
            },
            c2: {
              kind: 'pane',
              paneId: 'col-not-planned',
              render: (w, h) => renderBoardColumn('NotPln', ['#140'], 'muted', w, h, ctx),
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
              render: (w, h) => renderBoardColumn('Blockd', ['#192', '#193', '#194'], 'muted', w, h, ctx),
            },
            c7: {
              kind: 'pane',
              paneId: 'col-ready',
              render: (w, h) => renderBoardColumn('Ready', ['> #191', '#196', '#197'], 'success', w, h, ctx),
            },
            c8: {
              kind: 'pane',
              paneId: 'col-waiting',
              render: (w, h) => renderBoardColumn('Wait', ['#198'], 'info', w, h, ctx),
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
      title: 'Taskalisk — Dependency DAG (reduced: 33 nodes, 25 edges)',
      tabs: buildTabs('dag', {
        id: 'dag',
        title: 'DAG',
        layout: () => ({
          kind: 'split',
          splitId: 'dag-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.43 }),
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
      keyLegend: 'j/k move | space fold | f focus | p completed | e propose | q quit',
      statusMessage: 'DAG focused on #191 (4 reachable descendants)',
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
          state: createSplitPaneState({ ratio: 0.42 }),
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
      keyLegend: 'j/k select | s strict | o drawer | enter DAG | r rerun | q quit',
      statusMessage: 'Doctor: 1 error, 2 warnings (strict=off)',
    }),
  );

  const bundlesSurface = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — Offline Bundles & Budget Plans (.parley/receipts/)',
      tabs: buildTabs('bundles', {
        id: 'bundles',
        title: 'Bundles',
        layout: () => ({
          kind: 'split',
          splitId: 'bundles-split',
          direction: 'row',
          state: createSplitPaneState({ ratio: 0.40 }),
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
      keyLegend: 'j/k select | enter load | c compare-plans | b budget-plan | q quit',
      statusMessage: 'Loaded bundle.json (offline; titles and branches omitted)',
    }),
  );

  const modalBase = extractSurface(
    createTuiAppSkeleton({
      ctx,
      title: 'Taskalisk — flyingrobots/taskalisk (33 open nodes, 3 frontier, 2 batch)',
      tabs: buildTabs('frontier', {
        id: 'frontier',
        title: 'Frontier',
        layout: () => ({
          kind: 'split',
          splitId: 'frontier-modal-split',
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
      keyLegend: 'n/esc cancel (default) | y confirm',
      statusMessage: 'Awaiting confirmation for proposal on #191',
    }),
  );
  const modalBody = [
    'Proposal:         edge_edit proposal (A03)',
    'Target:           flyingrobots/taskalisk#191',
    'Diff:             .blocked_by: [] -> [#189]',
    'Approval binding: prop_8f2a... (body sha256:9f4c...)',
    '',
    '[n/esc] Cancel (default)    [y] Apply proposal',
  ].join('\n');
  const modalBox = boxSurface(modalBody, {
    width: 58,
    title: 'Confirm Edge Edit (Propose, then apply)',
    ctx,
  });
  const mx = Math.max(0, Math.floor((modalBase.width - modalBox.width) / 2));
  const my = Math.max(0, Math.floor((modalBase.height - modalBox.height) / 2));
  modalBase.fill({ char: ' ', empty: false }, mx, my, modalBox.width, modalBox.height);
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
