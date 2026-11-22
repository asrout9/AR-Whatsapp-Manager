import React, { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';

interface QuickSwitcherProps {
  accounts: any[];
  activeAccountId: string | null;
  onSelect: (id: string) => void;
  onClose: () => void;
}

export function QuickSwitcher({ accounts, activeAccountId, onSelect, onClose }: QuickSwitcherProps) {
  const { t } = useTranslation();
  const [query, setQuery] = useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  const [selectedIndex, setSelectedIndex] = useState(0);

  const filteredAccounts = accounts
    .filter((account) => 
      account.name.toLowerCase().includes(query.toLowerCase()) ||
      (account.emoji && account.emoji.includes(query))
    )
    .sort((a, b) => {
      // Pinned first, then active, then alphabetical
      if (a.isPinned && !b.isPinned) return -1;
      if (!a.isPinned && b.isPinned) return 1;
      if (a.id === activeAccountId && b.id !== activeAccountId) return -1;
      if (b.id === activeAccountId && a.id !== activeAccountId) return 1;
      return a.name.localeCompare(b.name);
    });

  useEffect(() => {
    inputRef.current?.focus();
    setSelectedIndex(0);
  }, []);

  useEffect(() => {
    setSelectedIndex(0);
  }, [query]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    switch (e.key) {
      case 'Escape':
        onClose();
        break;
      case 'ArrowDown':
        e.preventDefault();
        setSelectedIndex((prev) => Math.min(prev + 1, filteredAccounts.length - 1));
        break;
      case 'ArrowUp':
        e.preventDefault();
        setSelectedIndex((prev) => Math.max(prev - 1, 0));
        break;
      case 'Enter':
        e.preventDefault();
        if (filteredAccounts[selectedIndex]) {
          onSelect(filteredAccounts[selectedIndex].id);
        }
        break;
    }
  };

  const handleItemClick = (accountId: string) => {
    onSelect(accountId);
  };

  return (
    <div className="quick-switcher" style={{ width: '100%', maxWidth: '480px' }}>
      <div className="quick-switcher-header" style={{
        display: 'flex',
        alignItems: 'center',
        gap: 'var(--adwaita-space-3)',
        marginBottom: 'var(--adwaita-space-4)',
      }}>
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ color: 'var(--adwaita-text-tertiary)', flexShrink: 0 }}>
          <circle cx="11" cy="11" r="7" stroke="currentColor" strokeWidth="1.5" />
          <path d="M16 16l6 6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
        </svg>
        <input
          ref={inputRef}
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={handleKeyDown}
          placeholder={t('sidebar.searchPlaceholder')}
          className="input"
          style={{ flex: 1, padding: 'var(--adwaita-space-2) var(--adwaita-space-3)', fontSize: 'var(--adwaita-font-size-lg)' }}
          autoFocus
        />
        <kbd style={{
          padding: 'var(--adwaita-space-1) var(--adwaita-space-2)',
          fontSize: 'var(--adwaita-font-size-sm)',
          fontFamily: 'var(--adwaita-font-mono)',
          color: 'var(--adwaita-text-tertiary)',
          backgroundColor: 'var(--adwaita-bg)',
          border: '1px solid var(--adwaita-border)',
          borderRadius: 'var(--adwaita-radius-sm)',
        }}>
          Esc
        </kbd>
      </div>

      {filteredAccounts.length === 0 ? (
        <div className="quick-switcher-empty" style={{
          padding: 'var(--adwaita-space-6)',
          textAlign: 'center',
          color: 'var(--adwaita-text-tertiary)',
        }}>
          <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ marginBottom: 'var(--adwaita-space-3)', opacity: 0.5 }}>
            <circle cx="24" cy="24" r="21" stroke="currentColor" strokeWidth="1.5" strokeDasharray="6 3" />
            <path d="M16 16l16 16M32 16l-16 16" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
          </svg>
          <p>{query ? 'No accounts match your search' : 'No accounts available'}</p>
        </div>
      ) : (
        <ul className="quick-switcher-list" style={{
          listStyle: 'none',
          padding: 0,
          margin: 0,
          display: 'flex',
          flexDirection: 'column',
          gap: 'var(--adwaita-space-1)',
          maxHeight: '400px',
          overflowY: 'auto',
        }}>
          {filteredAccounts.map((account, index) => (
            <li
              key={account.id}
              onClick={() => handleItemClick(account.id)}
              onMouseEnter={() => setSelectedIndex(index)}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 'var(--adwaita-space-3)',
                padding: 'var(--adwaita-space-3) var(--adwaita-space-4)',
                borderRadius: 'var(--adwaita-radius-md)',
                backgroundColor: index === selectedIndex ? 'var(--adwaita-sidebar-row-active)' : 'transparent',
                border: index === selectedIndex ? '2px solid var(--adwaita-sidebar-row-active-border)' : 'none',
                color: index === selectedIndex ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-text)',
                cursor: 'pointer',
                transition: 'background-color var(--adwaita-duration-fast), color var(--adwaita-duration-fast)',
              }}
              role="option"
              aria-selected={index === selectedIndex}
            >
              <div className="account-avatar" style={{
                position: 'relative',
                flexShrink: 0,
                width: '40px',
                height: '40px',
                borderRadius: '50%',
                backgroundColor: account.color,
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                overflow: 'hidden',
              }}>
                {account.emoji ? (
                  <span style={{ fontSize: '1.5rem' }}>{account.emoji}</span>
                ) : (
                  <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ color: '#fff' }}>
                    <circle cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="1.5" />
                    <path d="M12 8c-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4-1.79-4-4-4zm0 2c1.105 0 2 .895 2 2s-.895 2-2 2-2-.895-2-2 .895-2 2-2z" fill="currentColor" />
                  </svg>
                )}
              </div>
              
              <div className="account-info" style={{ flex: 1, minWidth: 0 }}>
                <div className="account-name" style={{
                  fontWeight: 'var(--adwaita-font-weight-medium)',
                  fontSize: 'var(--adwaita-font-size-base)',
                  whiteSpace: 'nowrap',
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                }}>
                  {account.name}
                </div>
                <div className="account-meta" style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 'var(--adwaita-space-2)',
                  marginTop: '2px',
                  fontSize: 'var(--adwaita-font-size-sm)',
                  color: 'var(--adwaita-text-secondary)',
                }}>
                  {account.isPinned && <span>📌</span>}
                  {account.isMuted && <span>🔕</span>}
                  {account.isInCall && <span style={{ color: 'var(--adwaita-error-bg)' }}>📞 In call</span>}
                  {account.unreadCount > 0 && (
                    <span className="badge badge-sm" style={{ backgroundColor: 'var(--adwaita-error-bg)' }}>
                      {account.unreadCount}
                    </span>
                  )}
                </div>
              </div>
              
              {account.id === activeAccountId && (
                <span style={{ color: 'var(--adwaita-accent-bg)', fontWeight: 'var(--adwaita-font-weight-bold)' }}>
                  →
                </span>
              )}
            </li>
          ))}
        </ul>
      )}

      <div className="quick-switcher-hints" style={{
        display: 'flex',
        gap: 'var(--adwaita-space-4)',
        marginTop: 'var(--adwaita-space-4)',
        paddingTop: 'var(--adwaita-space-3)',
        borderTop: '1px solid var(--adwaita-border)',
        fontSize: 'var(--adwaita-font-size-sm)',
        color: 'var(--adwaita-text-tertiary)',
        flexWrap: 'wrap',
      }}>
        <span>↑↓ Navigate</span>
        <span>Enter Select</span>
        <span>Esc Close</span>
      </div>
    </div>
  );
}