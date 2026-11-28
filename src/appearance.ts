import { useEffect } from 'react';
import { api } from './api';
import type { Theme } from './types';

export function useAppearance(theme: Theme) {
  useEffect(() => {
    const system = matchMedia('(prefers-color-scheme: dark)');
    let timer: ReturnType<typeof setTimeout> | undefined;
    let previous: string | undefined;
    const apply = () => {
      clearTimeout(timer);
      const hour = new Date().getHours();
      const resolved = theme === 'time' ? (hour >= 7 && hour < 19 ? 'light' : 'dark')
        : theme === 'system' ? (system.matches ? 'dark' : 'light') : theme;
      document.documentElement.dataset.theme = resolved;
      if (theme === 'time') {
        if (resolved !== previous) void api.refreshAppearance().catch(() => {});
        // Recheck the local clock on minute boundaries, including clock/zone changes.
        timer = setTimeout(apply, 60_000 - Date.now() % 60_000);
      }
      previous = resolved;
    };
    apply();
    system.addEventListener('change', apply);
    window.addEventListener('focus', apply);
    document.addEventListener('visibilitychange', apply);
    return () => {
      clearTimeout(timer);
      system.removeEventListener('change', apply);
      window.removeEventListener('focus', apply);
      document.removeEventListener('visibilitychange', apply);
    };
  }, [theme]);
}
