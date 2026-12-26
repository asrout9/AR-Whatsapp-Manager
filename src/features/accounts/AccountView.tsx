import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useStore } from '../../store';

interface AccountViewProps {
  accountId: string;
}

/**
 * Account content region.
 *
 * Architecture note (Phase 1b/1c): the actual WhatsApp Web content is NOT an
 * <iframe> here. Each account is an isolated **borderless CEF window** created
 * by the Rust backend (see `engine/cef.rs`). This component renders an empty,
 * transparent placeholder that exactly covers the content area, and reports its
 * on-screen rect to Rust via `set_view_bounds` so the backend can position the
 * CEF window directly over this region. Loading/error state is driven by events
 * emitted from the backend, not by iframe onLoad/onError.
 */
export function AccountView({ accountId }: AccountViewProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const account = useStore((state) => state.accounts.find((a) => a.id === accountId));
  const isAlreadyConnected = account?.sessionState?.toLowerCase() === 'connected';
  const [isLoading, setIsLoading] = useState(!isAlreadyConnected);
  const [error, setError] = useState<string | null>(null);

  // Report this element's rect to the backend so it can position the borderless
  // CEF window over it. Re-runs on resize.
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const report = () => {
      const rect = el.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      invoke('set_view_bounds', {
        accountId,
        x: Math.round(rect.left * dpr),
        y: Math.round(rect.top * dpr),
        width: Math.round(rect.width * dpr),
        height: Math.round(rect.height * dpr),
      }).catch((err) => console.error('set_view_bounds failed:', err));
    };

    report();
    const ro = new ResizeObserver(report);
    ro.observe(el);
    window.addEventListener('resize', report);
    return () => {
      ro.disconnect();
      window.removeEventListener('resize', report);
    };
  }, [accountId]);

  // Listen for per-account title / session-state / load events from the backend.
  useEffect(() => {
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    const titleEvent = `account:${accountId}:title-changed`;
    listen<{ title: string }>(titleEvent, (event) => {
      const { title } = event.payload;
      useStore.getState().updateAccountFromTitle(accountId, title);
      // A title change means the page is now interactive.
      setIsLoading(false);
    }).then((fn) => { if (!cancelled) unlisteners.push(fn); else fn(); });

    const stateEvent = `account:${accountId}:session-state`;
    listen<{ state: string }>(stateEvent, (event) => {
      const { state } = event.payload;
      useStore.getState().updateAccount(accountId, { sessionState: state as any });
    }).then((fn) => { if (!cancelled) unlisteners.push(fn); else fn(); });

    const loadEvent = `account:${accountId}:load-finished`;
    listen<{ success: boolean }>(loadEvent, () => {
      setIsLoading(false);
    }).then((fn) => { if (!cancelled) unlisteners.push(fn); else fn(); });

    // Safety timeout: dismiss loading overlay after 3 seconds so slow
    // network or title changes never leave the overlay permanently stuck.
    const safetyTimer = setTimeout(() => {
      setIsLoading(false);
    }, 3000);

    return () => {
      cancelled = true;
      clearTimeout(safetyTimer);
      unlisteners.forEach((fn) => fn());
    };
  }, [accountId]);

  // Keyboard shortcuts for zoom.
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const handleZoomChange = async (zoom: number) => {
      try {
        await invoke('set_zoom', { accountId, zoom });
      } catch (err) {
        console.error('Zoom change failed:', err);
      }
    };
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === '=') {
        e.preventDefault();
        invoke<number>('get_zoom', { accountId }).then((z) => handleZoomChange(Math.min(3, z * 1.1)));
      }
      if ((e.ctrlKey || e.metaKey) && e.key === '-') {
        e.preventDefault();
        invoke<number>('get_zoom', { accountId }).then((z) => handleZoomChange(Math.max(0.5, z / 1.1)));
      }
      if ((e.ctrlKey || e.metaKey) && e.key === '0') {
        e.preventDefault();
        handleZoomChange(1.0);
      }
    };
    el.addEventListener('keydown', handleKeyDown);
    return () => el.removeEventListener('keydown', handleKeyDown);
  }, [accountId]);

  const handleReload = async () => {
    setIsLoading(true);
    setError(null);
    try {
      await invoke('reload', { accountId });
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Reload failed');
    }
  };

  return (
    <div
      ref={containerRef}
      className="webview-container"
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        backgroundColor: 'transparent',
      }}
      tabIndex={0}
    >
      {/* The real account content is a borderless CEF window positioned over
          this element by the Rust backend. This div is intentionally empty. */}

      {isLoading && !error && (
        <div className="loading-overlay" style={{
          position: 'absolute',
          inset: 0,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          backgroundColor: 'transparent',
          pointerEvents: 'none',
          zIndex: 10,
        }}>
          <div className="spinner" style={{ width: '40px', height: '40px', borderWidth: '3px', marginBottom: 'var(--adwaita-space-4)' }} />
          <p style={{ color: 'var(--adwaita-text-secondary)', fontSize: 'var(--adwaita-font-size-base)' }}>
            Loading WhatsApp Web...
          </p>
        </div>
      )}

      {error && (
        <div className="account-error" style={{
          position: 'absolute',
          inset: 0,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          padding: 'var(--adwaita-space-6)',
          textAlign: 'center',
          backgroundColor: 'var(--adwaita-bg)',
          zIndex: 11,
        }}>
          <h2 style={{ fontSize: 'var(--adwaita-font-size-xl)', fontWeight: 'var(--adwaita-font-weight-bold)', marginBottom: 'var(--adwaita-space-2)' }}>
            Failed to Load
          </h2>
          <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-4)', maxWidth: '400px' }}>
            {error}
          </p>
          <button className="btn btn-primary" onClick={handleReload}>Try Again</button>
        </div>
      )}
    </div>
  );
}