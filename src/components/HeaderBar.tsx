import React from 'react';
import { useStore } from '../store';
import { invoke } from '@tauri-apps/api/core';

export function HeaderBar({
  activeAccount,
  onSettingsClick,
  onAboutClick,
  onShortcutsClick,
  onNewAccountClick,
}: {
  activeAccount: any;
  onSettingsClick: () => void;
  onAboutClick: () => void;
  onShortcutsClick: () => void;
  onNewAccountClick: () => void;
}) {
  const { theme, setTheme, sidebarWidth, setSidebarWidth } = useStore();

  const handleThemeChange = (newTheme: 'light' | 'dark' | 'system') => {
    setTheme(newTheme);
    invoke('update_settings', { request: { appearance: { theme: newTheme } } });
  };

  return (
    <header className="header-bar" style={{
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      height: '48px',
      padding: '0 var(--adwaita-space-4)',
      backgroundColor: 'var(--adwaita-headerbar-bg)',
      borderBottom: '1px solid var(--adwaita-headerbar-border)',
      boxShadow: 'var(--adwaita-headerbar-shadow)',
      position: 'relative',
      zIndex: 'var(--adwaita-z-dropdown)',
      userSelect: 'none',
      '-webkit-app-region': 'drag',
    }}>
      {/* Left side - App title and account indicator */}
      <div className="header-left" style={{
        display: 'flex',
        alignItems: 'center',
        gap: 'var(--adwaita-space-3)',
        minWidth: 0,
      }}>
        <div className="app-title" style={{
          display: 'flex',
          alignItems: 'center',
          gap: 'var(--adwaita-space-2)',
          fontWeight: 'var(--adwaita-font-weight-bold)',
          fontSize: 'var(--adwaita-font-size-lg)',
          color: 'var(--adwaita-text)',
        }}>
          <svg width="28" height="28" viewBox="0 0 28 28" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ flexShrink: 0 }}>
            <circle cx="14" cy="14" r="12" stroke="currentColor" strokeWidth="1.5" strokeDasharray="4 2" />
            <path d="M7 16c0-7.732 6.268-14 14-14h8c4.418 0 8 3.582 8 8v4H7v-4z" fill="currentColor" />
            <path d="M17 12c0-4.418 3.582-8 8-8h4v20H21c-4.418 0-8-3.582-8-8z" fill="currentColor" />
          </svg>
          <span>AR WhatsApp Manager</span>
        </div>

        {activeAccount && (
          <div className="active-account-badge" style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-1)',
            padding: 'var(--adwaita-space-1) var(--adwaita-space-2)',
            backgroundColor: activeAccount.color,
            borderRadius: 'var(--adwaita-radius-full)',
            fontSize: 'var(--adwaita-font-size-sm)',
            fontWeight: 'var(--adwaita-font-weight-medium)',
            color: '#fff',
            textShadow: '0 1px 2px rgba(0,0,0,0.2)',
          }}>
            {activeAccount.emoji && <span>{activeAccount.emoji}</span>}
            <span>{activeAccount.name}</span>
            {activeAccount.unreadCount > 0 && (
              <span className="badge badge-sm" style={{
                backgroundColor: 'rgba(255,255,255,0.3)',
                color: '#fff',
              }}>
                {activeAccount.unreadCount}
              </span>
            )}
            {activeAccount.isInCall && (
              <span className="badge badge-sm" style={{
                backgroundColor: 'var(--adwaita-error-bg)',
                color: 'var(--adwaita-error-fg)',
                animation: 'pulse 1.5s infinite',
              }}>
                📞
              </span>
            )}
          </div>
        )}
      </div>

      {/* Center - Zoom controls (when account active) */}
      {activeAccount && (
        <div className="header-center" style={{
          display: 'flex',
          alignItems: 'center',
          gap: 'var(--adwaita-space-1)',
          position: 'absolute',
          left: '50%',
          transform: 'translateX(-50%)',
          '-webkit-app-region': 'no-drag',
        }}>
          <ZoomControl accountId={activeAccount.id} />
        </div>
      )}

      {/* Right side - Actions */}
      <div className="header-right" style={{
        display: 'flex',
        alignItems: 'center',
        gap: 'var(--adwaita-space-1)',
        '-webkit-app-region': 'no-drag',
      }}>
        <button
          className="btn btn-icon btn-icon-sm btn-flat"
          onClick={onNewAccountClick}
          aria-label="Add Account"
          style={{ '-webkit-app-region': 'no-drag' }}
        >
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
            <path d="M10 5v10M5 10h10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
          </svg>
        </button>

        <div className="divider-vertical" style={{ height: '24px', margin: '0 var(--adwaita-space-1)' }} />

        <button
          className="btn btn-icon btn-icon-sm btn-flat"
          onClick={onShortcutsClick}
          aria-label="Keyboard Shortcuts"
          style={{ '-webkit-app-region': 'no-drag' }}
        >
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <rect x="2" y="3" width="16" height="14" rx="2" stroke="currentColor" strokeWidth="1.5" />
            <path d="M5 9h10M5 13h6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            <circle cx="14" cy="15" r="1.5" fill="currentColor" />
          </svg>
        </button>

        <button
          className="btn btn-icon btn-icon-sm btn-flat"
          onClick={onSettingsClick}
          aria-label="Settings"
          style={{ '-webkit-app-region': 'no-drag' }}
        >
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <circle cx="10" cy="10" r="6" stroke="currentColor" strokeWidth="1.5" />
            <path d="M10 4v4M10 12v4M4 10h4M12 10h4" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            <path d="M6 6l3 3M14 6l-3 3M6 14l3-3M14 14l-3-3" stroke="currentColor" strokeWidth="1" strokeLinecap="round" />
          </svg>
        </button>

        <button
          className="btn btn-icon btn-icon-sm btn-flat"
          onClick={onAboutClick}
          aria-label="About"
          style={{ '-webkit-app-region': 'no-drag' }}
        >
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
            <path d="M10 6h.01M10 10v6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
          </svg>
        </button>

        {/* Window controls (handled by Tauri on Windows/Linux with CSD) */}
        <div className="window-controls" style={{
          display: 'flex',
          gap: '2px',
          marginLeft: 'var(--adwaita-space-2)',
          paddingLeft: 'var(--adwaita-space-2)',
          borderLeft: '1px solid var(--adwaita-border)',
          '-webkit-app-region': 'no-drag',
        }}>
          <button className="btn btn-icon btn-icon-sm btn-flat window-minimize" aria-label="Minimize">
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M5 10h10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
          </button>
          <button className="btn btn-icon btn-icon-sm btn-flat window-maximize" aria-label="Maximize">
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <rect x="4" y="4" width="12" height="12" rx="1" stroke="currentColor" strokeWidth="1.5" />
            </svg>
          </button>
          <button className="btn btn-icon btn-icon-sm btn-flat window-close" aria-label="Close">
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M6 6l8 8M14 6l-8 8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
          </button>
        </div>
      </div>
    </header>
  );
}

function ZoomControl({ accountId }: { accountId: string }) {
  const { invoke } = require('@tauri-apps/api/core');
  const [zoom, setZoom] = React.useState(100);

  React.useEffect(() => {
    invoke<number>('get_zoom', { accountId }).then(z => setZoom(Math.round(z * 100)));
  }, [accountId]);

  const changeZoom = async (delta: number) => {
    const newZoom = Math.max(50, Math.min(300, zoom + delta));
    setZoom(newZoom);
    await invoke('set_zoom', { accountId, zoom: newZoom / 100 });
  };

  const resetZoom = async () => {
    setZoom(100);
    await invoke('set_zoom', { accountId, zoom: 1.0 });
  };

  return (
    <div className="zoom-control" style={{
      display: 'flex',
      alignItems: 'center',
      gap: 'var(--adwaita-space-1)',
      backgroundColor: 'var(--adwaita-bg-alt)',
      border: '1px solid var(--adwaita-border)',
      borderRadius: 'var(--adwaita-radius-full)',
      padding: 'var(--adwaita-space-1) var(--adwaita-space-2)',
    }}>
      <button
        className="btn btn-icon btn-icon-sm btn-flat"
        onClick={() => changeZoom(-10)}
        aria-label="Zoom Out"
      >
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M4 8h8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
        </svg>
      </button>
      
      <span className="zoom-level" style={{
        fontSize: 'var(--adwaita-font-size-sm)',
        fontWeight: 'var(--adwaita-font-weight-medium)',
        fontVariantNumeric: 'tabular-nums',
        minWidth: '48px',
        textAlign: 'center',
        color: 'var(--adwaita-text)',
      }}>
        {zoom}%
      </span>
      
      <button
        className="btn btn-icon btn-icon-sm btn-flat"
        onClick={() => changeZoom(10)}
        aria-label="Zoom In"
      >
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M4 8h8M8 4v8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
        </svg>
      </button>
      
      <button
        className="btn btn-icon btn-icon-sm btn-flat"
        onClick={resetZoom}
        aria-label="Reset Zoom"
      >
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
          <circle cx="8" cy="8" r="6" stroke="currentColor" strokeWidth="1.5" />
          <path d="M8 4v8M4 8h8" stroke="currentColor" strokeWidth="1" strokeLinecap="round" opacity="0.5" />
        </svg>
      </button>
    </div>
  );
}