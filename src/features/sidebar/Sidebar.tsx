import React, { useRef, useEffect, useState, useCallback } from 'react';
import { useStore } from '../../store';
import { invoke } from '@tauri-apps/api/core';
import { AccountItem } from './AccountItem';
import { useTranslation } from 'react-i18next';

export function Sidebar({
  width,
  onWidthChange,
  accounts,
  activeAccountId,
  onAccountClick,
  onReorder,
}: {
  width: number;
  onWidthChange: (width: number) => void;
  accounts: any[];
  activeAccountId: string | null;
  onAccountClick: (id: string) => void;
  onReorder: (ids: string[]) => void;
}) {
  const { t } = useTranslation();
  const [showCreateAccount, setShowCreateAccount] = useState(false);
  const [draggingAccountId, setDraggingAccountId] = useState<string | null>(null);
  const [dragOverAccountId, setDragOverAccountId] = useState<string | null>(null);
  const sidebarRef = useRef<HTMLDivElement>(null);
  const handleRef = useRef<HTMLDivElement>(null);
  const [isResizing, setIsResizing] = useState(false);
  const startXRef = useRef(0);
  const startWidthRef = useRef(0);

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    setIsResizing(true);
    startXRef.current = e.clientX;
    startWidthRef.current = width;
    document.addEventListener('mousemove', handleMouseMove);
    document.addEventListener('mouseup', handleMouseUp);
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
  };

  const handleMouseMove = (e: MouseEvent) => {
    if (!isResizing) return;
    const delta = e.clientX - startXRef.current;
    const newWidth = Math.max(64, Math.min(420, startWidthRef.current + delta));
    onWidthChange(newWidth);
  };

  const handleMouseUp = () => {
    setIsResizing(false);
    document.removeEventListener('mousemove', handleMouseMove);
    document.removeEventListener('mouseup', handleMouseUp);
    document.body.style.cursor = '';
    document.body.style.userSelect = '';
  };

  useEffect(() => {
    return () => {
      document.removeEventListener('mousemove', handleMouseMove);
      document.removeEventListener('mouseup', handleMouseUp);
    };
  }, []);

  const handleDragStart = useCallback((e: React.DragEvent, accountId: string) => {
    setDraggingAccountId(accountId);
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', accountId);
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent, accountId: string) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    if (accountId !== draggingAccountId) {
      setDragOverAccountId(accountId);
    }
  }, [draggingAccountId]);

  const handleDragLeave = useCallback(() => {
    setDragOverAccountId(null);
  }, []);

  const handleDrop = useCallback((e: React.DragEvent, targetAccountId: string) => {
    e.preventDefault();
    const sourceAccountId = e.dataTransfer.getData('text/plain');
    if (sourceAccountId && sourceAccountId !== targetAccountId) {
      const ids = accounts.map(a => a.id);
      const sourceIndex = ids.indexOf(sourceAccountId);
      const targetIndex = ids.indexOf(targetAccountId);
      
      if (sourceIndex !== -1 && targetIndex !== -1) {
        const newIds = [...ids];
        const [removed] = newIds.splice(sourceIndex, 1);
        newIds.splice(targetIndex, 0, removed);
        onReorder(newIds);
      }
    }
    setDraggingAccountId(null);
    setDragOverAccountId(null);
  }, [accounts, onReorder]);

  const handleDragEnd = useCallback(() => {
    setDraggingAccountId(null);
    setDragOverAccountId(null);
  }, []);

  const isCollapsed = width <= 72;

  return (
    <div
      ref={sidebarRef}
      className="sidebar"
      style={{
        width: `${width}px`,
        minWidth: '64px',
        maxWidth: '420px',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: 'var(--adwaita-sidebar-bg)',
        borderRight: '1px solid var(--adwaita-sidebar-border)',
        overflow: 'hidden',
        position: 'relative',
        transition: 'width var(--adwaita-duration-fast) var(--adwaita-easing)',
      }}
      role="navigation"
      aria-label={t('sidebar.addAccount')}
    >
      {/* Header */}
      <div className="sidebar-header" style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        padding: 'var(--adwaita-space-3) var(--adwaita-space-4)',
        borderBottom: '1px solid var(--adwaita-sidebar-border)',
        flexShrink: 0,
        minHeight: '56px',
      }}>
        {!isCollapsed && (
          <h2 style={{
            fontSize: 'var(--adwaita-font-size-lg)',
            fontWeight: 'var(--adwaita-font-weight-bold)',
            color: 'var(--adwaita-text)',
            margin: 0,
            whiteSpace: 'nowrap',
            overflow: 'hidden',
            textOverflow: 'ellipsis',
          }}>
            {t('sidebar.addAccount')}
          </h2>
        )}
        
        <button
          className="btn btn-icon btn-icon-sm btn-flat"
          onClick={() => setShowCreateAccount(true)}
          aria-label={t('sidebar.addAccount')}
          style={{ flexShrink: 0 }}
        >
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
            <path d="M10 5v10M5 10h10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
          </svg>
        </button>
      </div>

      {/* Account List */}
      <div className="sidebar-list" style={{
        flex: 1,
        overflowY: 'auto',
        padding: 'var(--adwaita-space-2)',
      }}>
        {accounts.length === 0 ? (
          <div className="empty-state" style={{
            padding: 'var(--adwaita-space-6) var(--adwaita-space-3)',
            textAlign: 'center',
            color: 'var(--adwaita-text-tertiary)',
          }}>
            {!isCollapsed && (
              <>
                <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ marginBottom: 'var(--adwaita-space-3)', opacity: 0.5 }}>
                  <circle cx="24" cy="24" r="21" stroke="currentColor" strokeWidth="1.5" strokeDasharray="6 3" />
                  <path d="M12 27c0-9.939 8.061-18 18-18h12c6.627 0 12 5.373 12 12v6H12v-6z" fill="currentColor" />
                  <path d="M30 21c0-6.627 5.373-12 12-12h6v18H36c-6.627 0-12-5.373-12-12z" fill="currentColor" />
                </svg>
                <p style={{ fontSize: 'var(--adwaita-font-size-sm)', margin: 0 }}>
                  {t('sidebar.noAccounts')}
                </p>
              </>
            )}
          </div>
        ) : (
          <ul style={{ listStyle: 'none', padding: 0, margin: 0, display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
            {accounts.map((account) => (
              <AccountItem
                key={account.id}
                account={account}
                isActive={account.id === activeAccountId}
                isCollapsed={isCollapsed}
                isDragging={draggingAccountId === account.id}
                isDragOver={dragOverAccountId === account.id}
                onClick={() => onAccountClick(account.id)}
                onDragStart={(e) => handleDragStart(e, account.id)}
                onDragOver={(e) => handleDragOver(e, account.id)}
                onDragLeave={handleDragLeave}
                onDrop={(e) => handleDrop(e, account.id)}
                onDragEnd={handleDragEnd}
              />
            ))}
          </ul>
        )}
      </div>

      {/* Footer - Resize handle */}
      <div
        ref={handleRef}
        className="sidebar-resize-handle"
        onMouseDown={handleMouseDown}
        style={{
          position: 'absolute',
          right: 0,
          top: 0,
          bottom: 0,
          width: '8px',
          cursor: 'col-resize',
          backgroundColor: 'transparent',
          zIndex: 10,
          '&:hover': {
            backgroundColor: 'var(--adwaita-accent-bg)',
            opacity: 0.1,
          },
          '&:active': {
            backgroundColor: 'var(--adwaita-accent-bg)',
            opacity: 0.2,
          },
        }}
        aria-label="Resize sidebar"
        role="separator"
        tabIndex={0}
        onKeyDown={(e) => {
          if (e.key === 'ArrowLeft') onWidthChange(Math.max(64, width - 12));
          if (e.key === 'ArrowRight') onWidthChange(Math.min(420, width + 12));
          if (e.key === 'Home') onWidthChange(64);
          if (e.key === 'End') onWidthChange(260);
        }}
      >
        {!isCollapsed && (
          <div style={{
            position: 'absolute',
            right: '2px',
            top: '50%',
            transform: 'translateY(-50%)',
            width: '4px',
            height: '24px',
            backgroundColor: 'var(--adwaita-border)',
            borderRadius: '2px',
            opacity: 0.5,
            transition: 'opacity var(--adwaita-duration-fast)',
          }} />
        )}
      </div>
    </div>
  );
}