import { RouterProvider } from '@tanstack/react-router';
import { useEffect } from 'react';
import { desktopApi } from '../lib/desktop-ipc';
import { useStudioStore } from '../features/studio/model/studioStore';
import { createDesktopRouter } from './router';

const defaultRouter = createDesktopRouter();

export function App({
  router = defaultRouter,
}: {
  router?: ReturnType<typeof createDesktopRouter>;
}) {
  const initialize = useStudioStore((s) => s.initialize);
  const handleRenderEvent = useStudioStore((s) => s.handleRenderEvent);

  useEffect(() => {
    void initialize();
    const unlistenPromise = desktopApi.onRenderProgress((event) => {
      void handleRenderEvent(event);
    });
    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, [initialize, handleRenderEvent]);

  return <RouterProvider router={router} />;
}
