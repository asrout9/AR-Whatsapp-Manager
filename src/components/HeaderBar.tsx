import React from 'react';
import { invoke } from '@tauri-apps/api/core';
import { AppIcon } from './AppIcon';

type DragStyle = React.CSSProperties & { '-webkit-app-region'?: 'drag' | 'no-drag' };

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
  return (
    <header
      className="header-bar"
      onMouseDown={(e) => {
        const target = e.target as HTMLElement;
        if (e.buttons === 1 && !target.closest('button, input, [role="button"], .zoom-control')) {
          invoke('window_start_dragging').catch(console.error);
        }
      }}
      onDoubleClick={(e) => {
        const target = e.target as HTMLElement;
        if (!target.closest('button, input, [role="button"], .zoom-control')) {
          invoke('window_toggle_maximize').catch(console.error);
        }
      }}
      style={{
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
      } as DragStyle}
    >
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
          <AppIcon size={26} />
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
        } as DragStyle}>
          <ZoomControl accountId={activeAccount.id} />
        </div>
      )}

      {/* Right side - Actions */}
      <div className="header-right" style={{
        display: 'flex',
        alignItems: 'center',
        gap: 'var(--adwaita-space-1)',
        '-webkit-app-region': 'no-drag',
      } as DragStyle}>
        <button
          className="btn btn-icon btn-icon-md btn-flat"
          onClick={onNewAccountClick}
          aria-label="Add Account"
          title="Add Account"
          style={{
            '-webkit-app-region': 'no-drag',
            width: '36px',
            height: '36px',
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 0,
          } as DragStyle}
        >
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="10" />
            <line x1="12" y1="8" x2="12" y2="16" />
            <line x1="8" y1="12" x2="16" y2="12" />
          </svg>
        </button>

        <div className="divider-vertical" style={{ height: '24px', margin: '0 var(--adwaita-space-1)' }} />

        <button
          className="btn btn-icon btn-icon-md btn-flat"
          onClick={onShortcutsClick}
          aria-label="Keyboard Shortcuts"
          title="Keyboard Shortcuts"
          style={{
            '-webkit-app-region': 'no-drag',
            width: '36px',
            height: '36px',
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 0,
          } as DragStyle}
        >
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <rect x="2" y="4" width="20" height="16" rx="2" />
            <line x1="6" y1="8" x2="6.01" y2="8" />
            <line x1="10" y1="8" x2="10.01" y2="8" />
            <line x1="14" y1="8" x2="14.01" y2="8" />
            <line x1="18" y1="8" x2="18.01" y2="8" />
            <line x1="6" y1="12" x2="6.01" y2="12" />
            <line x1="10" y1="12" x2="10.01" y2="12" />
            <line x1="14" y1="12" x2="14.01" y2="12" />
            <line x1="18" y1="12" x2="18.01" y2="12" />
            <line x1="8" y1="16" x2="16" y2="16" />
          </svg>
        </button>

        <button
          className="btn btn-icon btn-icon-md btn-flat"
          onClick={onSettingsClick}
          aria-label="Settings"
          title="Settings"
          style={{
            '-webkit-app-region': 'no-drag',
            width: '36px',
            height: '36px',
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 0,
          } as DragStyle}
        >
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
            <circle cx="12" cy="12" r="3" />
          </svg>
        </button>

        <button
          className="btn btn-icon btn-icon-md btn-flat"
          onClick={onAboutClick}
          aria-label="About"
          title="About"
          style={{
            '-webkit-app-region': 'no-drag',
            width: '36px',
            height: '36px',
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 0,
          } as DragStyle}
        >
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="10" />
            <line x1="12" y1="16" x2="12" y2="12" />
            <line x1="12" y1="8" x2="12.01" y2="8" />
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
        } as DragStyle}>
          <button
            className="btn btn-icon btn-icon-sm btn-flat window-minimize"
            aria-label="Minimize"
            onClick={() => invoke('window_minimize')}
          >
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M5 10h10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
          </button>
          <button
            className="btn btn-icon btn-icon-sm btn-flat window-maximize"
            aria-label="Maximize"
            onClick={() => invoke('window_toggle_maximize')}
          >
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <rect x="4" y="4" width="12" height="12" rx="1" stroke="currentColor" strokeWidth="1.5" />
            </svg>
          </button>
          <button
            className="btn btn-icon btn-icon-sm btn-flat window-close"
            aria-label="Close"
            onClick={() => invoke('window_close')}
          >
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