import {
  createSurface,
  stringToSurface,
  type BijouContext,
  type Surface,
} from '@flyingrobots/bijou';
import {
  clipToWidth,
  type FramedApp,
} from '@flyingrobots/bijou-tui';
import {
  createTuiAppSkeleton,
  type SkeletonMsg,
  type SkeletonPageModel,
} from '@flyingrobots/bijou-tui-app';

const APP_TITLE = 'Taskalisk';

/**
 * Render a single-line title centered horizontally and vertically within a surface.
 */
export function renderCenteredTitleSurface(
  title: string,
  width: number,
  height: number,
): Surface {
  if (width <= 0 || height <= 0) {
    return createSurface(0, 0);
  }

  const clipped = clipToWidth(title, width);
  const labelWidth = Math.min(width, clipped.length);
  const surface = createSurface(width, height);
  if (labelWidth === 0) {
    return surface;
  }

  const x = Math.max(0, Math.floor((width - labelWidth) / 2));
  const y = Math.max(0, Math.floor((height - 1) / 2));
  surface.blit(stringToSurface(clipped, labelWidth, 1), x, y);
  return surface;
}

/**
 * Create the Taskalisk framed Bijou application shell.
 */
export function createTaskaliskApp(
  ctx: BijouContext,
): FramedApp<SkeletonPageModel, SkeletonMsg> {
  return createTuiAppSkeleton({
    ctx,
    title: APP_TITLE,
    tabs: [
      {
        id: 'home',
        title: APP_TITLE,
        render: (width, height) => renderCenteredTitleSurface(APP_TITLE, width, height),
      },
    ],
    statusMessage: ({ activeTabTitle }) => `${activeTabTitle} ready`,
  });
}
