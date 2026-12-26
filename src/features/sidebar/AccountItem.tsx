import React from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { Modal } from '../../components/Modal';

interface AccountItemProps {
  account: any;
  isActive: boolean;
  isCollapsed: boolean;
  isDragging: boolean;
  isDragOver: boolean;
  onClick: () => void;
  onDragStart: (e: React.DragEvent) => void;
  onDragOver: (e: React.DragEvent) => void;
  onDragLeave: () => void;
  onDrop: (e: React.DragEvent) => void;
  onDragEnd: () => void;
}

export function AccountItem({
  account,
  isActive,
  isCollapsed,
  isDragging,
  isDragOver,
  onClick,
  onDragStart,
  onDragOver,
  onDragLeave,
  onDrop,
  onDragEnd,
}: AccountItemProps) {
  const { t } = useTranslation();
  const [showMenu, setShowMenu] = React.useState(false);
  const [showDeleteConfirm, setShowDeleteConfirm] = React.useState(false);
  const menuRef = React.useRef<HTMLDivElement>(null);

  React.useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setShowMenu(false);
      }
    };
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const sessionStateColors: Record<string, string> = {
    Connected: 'var(--adwaita-success-bg)',
    NeedsLogin: 'var(--adwaita-warning-bg)',
    LoggedOut: 'var(--adwaita-error-bg)',
    Offline: 'var(--adwaita-text-tertiary)',
    InCall: 'var(--adwaita-accent-bg)',
    Unknown: 'var(--adwaita-text-tertiary)',
  };

  const sessionStateLabels: Record<string, string> = {
    Connected: t('sidebar.connected'),
    NeedsLogin: t('sidebar.needsLogin'),
    LoggedOut: t('sidebar.loggedOut'),
    Offline: t('sidebar.offline'),
    InCall: t('sidebar.inCall'),
    Unknown: '',
  };

  const getAvatar = () => {
    if (account.avatarPath) {
      return <img src={account.avatarPath} alt="" style={{ width: '32px', height: '32px', borderRadius: '50%', objectFit: 'cover' }} />;
    }
    if (account.emoji) {
      return <span style={{ fontSize: '1.25rem', lineHeight: 1 }}>{account.emoji}</span>;
    }
    return (
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ color: 'var(--adwaita-text-tertiary)' }}>
        <circle cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="1.5" />
        <path d="M12 8c-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4-1.79-4-4-4zm0 2c1.105 0 2 .895 2 2s-.895 2-2 2-2-.895-2-2 .895-2 2-2z" fill="currentColor" />
      </svg>
    );
  };

  const handleMenuAction = async (action: string) => {
    setShowMenu(false);
    switch (action) {
      case 'pin':
        await invoke('update_account', { request: { id: account.id, is_pinned: !account.isPinned } });
        break;
      case 'mute':
        await invoke('update_account', { request: { id: account.id, is_muted: !account.isMuted } });
        break;
      case 'edit':
        // TODO: Open edit dialog
        break;
      case 'zoom-in':
        await invoke('set_zoom', { accountId: account.id, zoom: Math.min(3, account.zoom + 0.1) });
        break;
      case 'zoom-out':
        await invoke('set_zoom', { accountId: account.id, zoom: Math.max(0.5, account.zoom - 0.1) });
        break;
      case 'zoom-reset':
        await invoke('set_zoom', { accountId: account.id, zoom: 1.0 });
        break;
      case 'hibernate':
        // TODO: Implement hibernation
        break;
      case 'delete':
        setShowDeleteConfirm(true);
        break;
    }
  };

  return (
    <li style={{ position: 'relative' }}>
      <div
        draggable={!isCollapsed}
        onDragStart={onDragStart}
        onDragOver={onDragOver}
        onDragLeave={onDragLeave}
        onDrop={onDrop}
        onDragEnd={onDragEnd}
        onClick={onClick}
        onContextMenu={(e) => {
          e.preventDefault();
          setShowMenu(true);
        }}
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 'var(--adwaita-space-2)',
          padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
          borderRadius: 'var(--adwaita-radius-md)',
          backgroundColor: isActive 
            ? 'var(--adwaita-sidebar-row-active)' 
            : isDragOver 
              ? 'var(--adwaita-accent-bg)' 
              : 'transparent',
          border: isActive ? '2px solid var(--adwaita-sidebar-row-active-border)' : 'none',
          color: isActive ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-text)',
          cursor: isDragging ? 'grabbing' : 'pointer',
          opacity: isDragging ? 0.5 : 1,
          transition: 'background-color var(--adwaita-duration-fast), color var(--adwaita-duration-fast)',
          minHeight: '48px',
          position: 'relative',
          userSelect: 'none',
        }}
        aria-selected={isActive}
        aria-current={isActive ? 'true' : undefined}
        role="option"
      >
        {/* Drag handle (visible on hover) */}
        {!isCollapsed && !isDragging && (
          <div className="drag-handle" style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            color: 'var(--adwaita-text-tertiary)',
            cursor: 'grab',
            padding: 'var(--adwaita-space-1)',
            opacity: 0,
            transition: 'opacity var(--adwaita-duration-fast)',
          }}>
            <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M4 4h8M4 8h8M4 12h8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
          </div>
        )}

        {/* Avatar */}
        <div className="account-avatar" style={{
          position: 'relative',
          flexShrink: 0,
          width: '36px',
          height: '36px',
          borderRadius: '50%',
          backgroundColor: account.color,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          overflow: 'hidden',
          boxShadow: '0 1px 3px rgba(0,0,0,0.1)',
        }}>
          {getAvatar()}
          
          {/* Status indicator */}
          <div className="status-indicator" style={{
            position: 'absolute',
            bottom: 0,
            right: 0,
            width: '10px',
            height: '10px',
            borderRadius: '50%',
            backgroundColor: sessionStateColors[account.sessionState] || 'transparent',
            border: '2px solid var(--adwaita-sidebar-bg)',
            boxShadow: '0 1px 2px rgba(0,0,0,0.1)',
          }} 
          aria-label={sessionStateLabels[account.sessionState]}
          />
          
          {/* In-call indicator */}
          {account.isInCall && (
            <div className="call-indicator" style={{
              position: 'absolute',
              inset: -2,
              borderRadius: '50%',
              border: '2px solid var(--adwaita-error-bg)',
              animation: 'pulse 1.5s infinite',
            }} />
          )}
        </div>

        {/* Account info */}
        {!isCollapsed && (
          <div className="account-info" style={{
            flex: 1,
            minWidth: 0,
            overflow: 'hidden',
          }}>
            <div className="account-name" style={{
              fontWeight: 'var(--adwaita-font-weight-medium)',
              fontSize: 'var(--adwaita-font-size-base)',
              whiteSpace: 'nowrap',
              overflow: 'hidden',
              textOverflow: 'ellipsis',
              color: isActive ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-text)',
            }}>
              {account.name}
            </div>
            
            <div className="account-status" style={{
              display: 'flex',
              alignItems: 'center',
              gap: 'var(--adwaita-space-2)',
              marginTop: '2px',
              fontSize: 'var(--adwaita-font-size-sm)',
            }}>
              <span style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                color: sessionStateColors[account.sessionState] || 'var(--adwaita-text-tertiary)',
              }}>
                <span style={{
                  width: '6px',
                  height: '6px',
                  borderRadius: '50%',
                  backgroundColor: 'currentColor',
                  flexShrink: 0,
                }} />
                {sessionStateLabels[account.sessionState]}
              </span>
              
              {account.isMuted && (
                <span style={{ color: 'var(--adwaita-text-tertiary)', fontSize: '12px' }}>
                  🔕
                </span>
              )}
              
              {account.isPinned && (
                <span style={{ color: 'var(--adwaita-warning-bg)', fontSize: '12px' }}>
                  📌
                </span>
              )}
            </div>
          </div>
        )}

        {/* Unread badge */}
        {account.unreadCount > 0 && (
          <span className="badge" style={{
            flexShrink: 0,
            backgroundColor: isActive ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-error-bg)',
            color: isActive ? 'var(--adwaita-accent-fg)' : 'var(--adwaita-error-fg)',
          }}>
            {account.unreadCount > 99 ? '99+' : account.unreadCount}
          </span>
        )}

        {/* Menu button */}
        {!isCollapsed && (
          <button
            className="btn btn-icon btn-icon-sm btn-flat"
            onClick={(e) => {
              e.stopPropagation();
              setShowMenu(!showMenu);
            }}
            aria-label="Account options"
            aria-expanded={showMenu}
            aria-haspopup="menu"
            style={{
              flexShrink: 0,
              opacity: 0,
              transition: 'opacity var(--adwaita-duration-fast)',
              color: 'var(--adwaita-text-tertiary)',
            }}
          >
            <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
              <circle cx="10" cy="10" r="1.5" fill="currentColor" />
              <circle cx="10" cy="5" r="1.5" fill="currentColor" />
              <circle cx="10" cy="15" r="1.5" fill="currentColor" />
            </svg>
          </button>
        )}
      </div>

      {/* Hover effects for drag handle and menu button */}
      <style>{`
        li:hover .drag-handle,
        li:hover .btn-icon {
          opacity: 1 !important;
        }
        li:focus-within .drag-handle,
        li:focus-within .btn-icon {
          opacity: 1 !important;
        }
      `}</style>

      {/* Context Menu */}
      {showMenu && (
        <div
          ref={menuRef}
          className="account-context-menu"
          role="menu"
          style={{
            position: 'absolute',
            top: '100%',
            right: 'var(--adwaita-space-2)',
            zIndex: 'var(--adwaita-z-popover)',
            backgroundColor: 'var(--adwaita-card-bg)',
            border: '1px solid var(--adwaita-card-border)',
            borderRadius: 'var(--adwaita-radius-md)',
            boxShadow: 'var(--adwaita-shadow-lg)',
            padding: 'var(--adwaita-space-1)',
            minWidth: '200px',
            animation: 'scaleIn var(--adwaita-duration-fast) var(--adwaita-easing-emphasized)',
          }}
        >
          <div role="menuitem" onClick={() => handleMenuAction('pin')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            {account.isPinned ? '📌' : '📍'} {t(account.isPinned ? 'sidebar.unpin' : 'sidebar.pin')}
          </div>
          
          <div role="menuitem" onClick={() => handleMenuAction('mute')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            {account.isMuted ? '🔔' : '🔕'} {t(account.isMuted ? 'sidebar.unmute' : 'sidebar.mute')}
          </div>
          
          <div className="divider" />
          
          <div role="menuitem" onClick={() => handleMenuAction('edit')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            ✏️ {t('sidebar.edit')}
          </div>
          
          <div className="divider" />
          
          <div role="menuitem" onClick={() => handleMenuAction('zoom-in')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            🔍+ {t('sidebar.zoomIn')}
          </div>
          
          <div role="menuitem" onClick={() => handleMenuAction('zoom-out')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            🔍- {t('sidebar.zoomOut')}
          </div>
          
          <div role="menuitem" onClick={() => handleMenuAction('zoom-reset')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            🔍↺ {t('sidebar.zoomReset')}
          </div>
          
          <div className="divider" />
          
          <div role="menuitem" onClick={() => handleMenuAction('hibernate')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-text)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            💤 {t('sidebar.hibernate')}
          </div>
          
          <div className="divider" />
          
          <div role="menuitem" onClick={() => handleMenuAction('delete')} style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            borderRadius: 'var(--adwaita-radius-sm)',
            color: 'var(--adwaita-error-bg)',
            cursor: 'pointer',
            fontSize: 'var(--adwaita-font-size-base)',
          }}>
            🗑️ {t('sidebar.delete')}
          </div>
        </div>
      )}

      <Modal isOpen={showDeleteConfirm} onClose={() => setShowDeleteConfirm(false)}>
        <div style={{ maxWidth: '420px', padding: 'var(--adwaita-space-4)' }}>
          <h2 style={{ fontSize: 'var(--adwaita-font-size-xl)', fontWeight: 'var(--adwaita-font-weight-bold)', marginBottom: 'var(--adwaita-space-2)' }}>
            {t('account.deleteAccount', 'Delete Account')}
          </h2>
          <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-4)', lineHeight: 1.5 }}>
            {t('account.deleteConfirm', 'Are you sure you want to delete this account? This will remove all local data for this account.')}
          </p>
          <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 'var(--adwaita-space-2)' }}>
            <button className="btn btn-secondary" onClick={() => setShowDeleteConfirm(false)}>
              {t('dialogs.cancel', 'Cancel')}
            </button>
            <button
              className="btn btn-destructive"
              onClick={async () => {
                setShowDeleteConfirm(false);
                try {
                  await invoke('delete_account', { accountId: account.id });
                } catch (err) {
                  console.error('Failed to delete account:', err);
                }
              }}
            >
              {t('dialogs.delete', 'Delete')}
            </button>
          </div>
        </div>
      </Modal>
    </li>
  );
}