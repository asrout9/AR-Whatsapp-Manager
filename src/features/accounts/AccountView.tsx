import React, { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from '../../store';

interface AccountViewProps {
  accountId: string;
}

export function AccountView({ accountId }: AccountViewProps) {
  const { invoke: invokeStore } = useStore();
  const webviewRef = useRef<HTMLIFrameElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [src, setSrc] = useState<string>('https://web.whatsapp.com');

  useEffect(() => {
    const loadAccount = async () => {
      setIsLoading(true);
      setError(null);
      
      try {
        // Navigate to WhatsApp Web
        await invoke('navigate', { accountId, url: 'https://web.whatsapp.com' });
        setSrc('https://web.whatsapp.com');
      } catch (err) {
        setError(err instanceof Error ? err.message : 'Failed to load account');
      } finally {
        setIsLoading(false);
      }
    };

    loadAccount();

    // Listen for title changes to update unread count
    const unlisten = invoke('listen', { event: `account:${accountId}:title-changed` })
      .then((unlistenFn) => unlistenFn((event: any) => {
        const { title } = event.payload;
        invokeStore('updateAccountFromTitle', accountId, title);
      }));

    return () => {
      unlisten.then(fn => fn?.());
    };
  }, [accountId]);

  const handleLoad = () => {
    setIsLoading(false);
  };

  const handleError = () => {
    setError('Failed to load WhatsApp Web. Check your connection.');
    setIsLoading(false);
  };

  const handleReload = async () => {
    setIsLoading(true);
    setError(null);
    try {
      await invoke('reload', { accountId });
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Reload failed');
    } finally {
      setIsLoading(false);
    }
  };

  const handleZoomChange = async (zoom: number) => {
    try {
      await invoke('set_zoom', { accountId, zoom });
    } catch (err) {
      console.error('Zoom change failed:', err);
    }
  };

  // Keyboard shortcuts for zoom
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === '=') {
        e.preventDefault();
        invoke('get_zoom', { accountId }).then((z: number) => handleZoomChange(Math.min(3, z * 1.1)));
      }
      if ((e.ctrlKey || e.metaKey) && e.key === '-') {
        e.preventDefault();
        invoke('get_zoom', { accountId }).then((z: number) => handleZoomChange(Math.max(0.5, z / 1.1)));
      }
      if ((e.ctrlKey || e.metaKey) && e.key === '0') {
        e.preventDefault();
        handleZoomChange(1.0);
      }
    };

    containerRef.current?.addEventListener('keydown', handleKeyDown);
    return () => containerRef.current?.removeEventListener('keydown', handleKeyDown);
  }, [accountId]);

  // Wheel zoom with Ctrl
  useEffect(() => {
    const handleWheel = (e: WheelEvent) => {
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        invoke('get_zoom', { accountId }).then((z: number) => {
          const newZoom = Math.max(0.5, Math.min(3, z - e.deltaY * 0.001));
          handleZoomChange(newZoom);
        });
      }
    };

    containerRef.current?.addEventListener('wheel', handleWheel, { passive: false });
    return () => containerRef.current?.removeEventListener('wheel', handleWheel);
  }, [accountId]);

  if (error) {
    return (
      <div className="account-error" style={{
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        height: '100%',
        padding: 'var(--adwaita-space-6)',
        textAlign: 'center',
        backgroundColor: 'var(--adwaita-bg)',
      }}>
        <svg width="64" height="64" viewBox="0 0 64 64" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ marginBottom: 'var(--adwaita-space-4)', color: 'var(--adwaita-error-bg)' }}>
          <circle cx="32" cy="32" r="28" stroke="currentColor" strokeWidth="2" />
          <path d="M22 32l8 8 16-16" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
        <h2 style={{ fontSize: 'var(--adwaita-font-size-xl)', fontWeight: 'var(--adwaita-font-weight-bold)', marginBottom: 'var(--adwaita-space-2)' }}>
          Failed to Load
        </h2>
        <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-4)', maxWidth: '400px' }}>
          {error}
        </p>
        <button className="btn btn-primary" onClick={handleReload}>
          Try Again
        </button>
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      className="webview-container"
      style={{
        width: '100%',
        height: '100%',
        position: 'relative',
        backgroundColor: '#f0f2f5', // WhatsApp Web light theme background
      }}
      tabIndex={0}
    >
      <iframe
        ref={webviewRef}
        src={src}
        title="WhatsApp Web"
        style={{
          width: '100%',
          height: '100%',
          border: 'none',
          backgroundColor: 'transparent',
        }}
        onLoad={handleLoad}
        onError={handleError}
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-downloads allow-modals allow-presentation"
        allow="camera; microphone; clipboard-read; clipboard-write; display-capture"
        referrerPolicy="origin"
      />
      
      {isLoading && (
        <div className="loading-overlay" style={{
          position: 'absolute',
          inset: 0,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          backgroundColor: '#f0f2f5',
          zIndex: 10,
          transition: 'opacity var(--adwaita-duration-normal)',
        }}>
          <div className="spinner" style={{ width: '40px', height: '40px', borderWidth: '3px', marginBottom: 'var(--adwaita-space-4)' }} />
          <p style={{ color: 'var(--adwaita-text-secondary)', fontSize: 'var(--adwaita-font-size-base)' }}>
            Loading WhatsApp Web...
          </p>
        </div>
      )}
    </div>
  );
}