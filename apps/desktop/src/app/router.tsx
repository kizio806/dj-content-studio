import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
  type RouterHistory,
} from '@tanstack/react-router';
import { DesktopShell } from '../components/layout/DesktopShell';
import { DashboardView } from '../features/projects/components/DashboardView';
import { SettingsView } from '../features/settings/components/SettingsView';
import { StudioPage } from '../features/studio/components/StudioPage';

const rootRoute = createRootRoute({
  component: DesktopShell,
});

const dashboardRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  component: DashboardView,
});

const projectRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/project',
  component: StudioPage,
});

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/settings',
  component: SettingsView,
});

const routeTree = rootRoute.addChildren([dashboardRoute, projectRoute, settingsRoute]);

export function createDesktopRouter(history?: RouterHistory) {
  return createRouter({
    routeTree,
    history: history ?? createHashHistory(),
  });
}

export const router = createDesktopRouter();

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
