import React from 'react';
import { useTranslation } from 'react-i18next';
import { SharedFile } from '../../store';

interface SharePickerProps {
  files: SharedFile[];
  accounts: any[];
  onSelect: (accountId: string) => void;
  onClose: () => void;
}

export function SharePicker({ files, accounts, onSelect, onClose }: SharePickerProps) {
  const { t } = useTranslation();

  const formatFileSize = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  const getFileIcon = (mimeType: string) => {
    if (mimeType.startsWith('image/')) return '🖼️';
    if (mimeType.startsWith('video/')) return '🎥';
    if (mimeType.startsWith('audio/')) return '🎵';
    if (mimeType === 'application/pdf') return '📄';
    if (mimeType.startsWith('text/')) return '📝';
    return '📎';
  };

  return (
    <div className="share-picker" style={{ maxWidth: '480px' }}>
      <div className="share-picker-header" style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        marginBottom: 'var(--adwaita-space-4)',
      }}>
        <h2 style={{ fontSize: 'var(--adwaita-font-size-xl)', fontWeight: 'var(--adwaita-font-weight-bold)', margin: 0 }}>
          {t('share.title')}
        </h2>
        <button className="btn btn-icon btn-icon-md btn-flat" onClick={onClose} aria-label="Close">
          <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
            <path d="M5 5l10 10M15 5l-10 10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
          </svg>
        </button>
      </div>

      {files.length > 0 && (
        <div className="share-files-preview" style={{
          backgroundColor: 'var(--adwaita-bg)',
          border: '1px solid var(--adwaita-border)',
          borderRadius: 'var(--adwaita-radius-md)',
          padding: 'var(--adwaita-space-3)',
          marginBottom: 'var(--adwaita-space-4)',
          maxHeight: '200px',
          overflowY: 'auto',
        }}>
          <div style={{
            display: 'flex',
            alignItems: 'center',
            gap: 'var(--adwaita-space-2)',
            marginBottom: 'var(--adwaita-space-2)',
            fontSize: 'var(--adwaita-font-size-sm)',
            fontWeight: 'var(--adwaita-font-weight-medium)',
            color: 'var(--adwaita-text-secondary)',
          }}>
            <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M13.5 2H8.5L4 6.5v10c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V6.5L13.5 2z" stroke="currentColor" strokeWidth="1.5" />
              <path d="M8 4v8M8 12h.01" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
            </svg>
            <span>{t('share.filesReady', { count: files.length })}</span>
          </div>
          
          <ul style={{ listStyle: 'none', padding: 0, margin: 0, display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-2)' }}>
            {files.slice(0, 10).map((file, index) => (
              <li key={`${file.path}-${index}`} style={{
                display: 'flex',
                alignItems: 'center',
                gap: 'var(--adwaita-space-3)',
                padding: 'var(--adwaita-space-2)',
                backgroundColor: 'var(--adwaita-bg-alt)',
                borderRadius: 'var(--adwaita-radius-sm)',
              }}>
                <span style={{ fontSize: '1.5rem' }}>{getFileIcon(file.mimeType)}</span>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{
                    fontWeight: 'var(--adwaita-font-weight-medium)',
                    whiteSpace: 'nowrap',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                  }}>
                    {file.name}
                  </div>
                  <div style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text-tertiary)' }}>
                    {formatFileSize(file.size)}
                  </div>
                </div>
                {file.thumbnail && (
                  <img src={`data:image/png;base64,${btoa(String.fromCharCode(...file.thumbnail))}`} alt="" style={{ width: '32px', height: '32px', borderRadius: 'var(--adwaita-radius-sm)', objectFit: 'cover' }} />
                )}
              </li>
            ))}
            {files.length > 10 && (
              <li style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                padding: 'var(--adwaita-space-2)',
                color: 'var(--adwaita-text-tertiary)',
                fontSize: 'var(--adwaita-font-size-sm)',
              }}>
                +{files.length - 10} more files
              </li>
            )}
          </ul>
        </div>
      )}

      <p style={{ marginBottom: 'var(--adwaita-space-4)', color: 'var(--adwaita-text-secondary)', fontSize: 'var(--adwaita-font-size-base)' }}>
        {t('share.selectAccount')}
      </p>

      <div className="share-account-list" style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 'var(--adwaita-space-2)',
        maxHeight: '300px',
        overflowY: 'auto',
      }}>
        {accounts.map((account) => (
          <button
            key={account.id}
            onClick={() => onSelect(account.id)}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 'var(--adwaita-space-3)',
              padding: 'var(--adwaita-space-3) var(--adwaita-space-4)',
              backgroundColor: 'var(--adwaita-card-bg)',
              border: '1px solid var(--adwaita-card-border)',
              borderRadius: 'var(--adwaita-radius-md)',
              cursor: 'pointer',
              textAlign: 'left',
              width: '100%',
              transition: 'background-color var(--adwaita-duration-fast), border-color var(--adwaita-duration-fast)',
            }}
            onMouseEnter={(e) => e.currentTarget.style.backgroundColor = 'var(--adwaita-sidebar-row-hover)'}
            onMouseLeave={(e) => e.currentTarget.style.backgroundColor = 'var(--adwaita-card-bg)'}
          >
            <div className="account-avatar" style={{
              position: 'relative',
              flexShrink: 0,
              width: '44px',
              height: '44px',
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
              <div style={{
                fontWeight: 'var(--adwaita-font-weight-medium)',
                fontSize: 'var(--adwaita-font-size-base)',
                whiteSpace: 'nowrap',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
              }}>
                {account.name}
              </div>
              <div style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text-secondary)' }}>
                {account.sessionState === 'Connected' ? '🟢 Ready' : 
                 account.sessionState === 'NeedsLogin' ? '🟡 Needs login' : 
                 '⚪ Offline'}
              </div>
            </div>
            
            {account.unreadCount > 0 && (
              <span className="badge" style={{ backgroundColor: 'var(--adwaita-error-bg)' }}>
                {account.unreadCount}
              </span>
            )}
          </button>
        ))}
      </div>

      <div className="share-picker-footer" style={{
        display: 'flex',
        justifyContent: 'flex-end',
        gap: 'var(--adwaita-space-2)',
        marginTop: 'var(--adwaita-space-4)',
        paddingTop: 'var(--adwaita-space-3)',
        borderTop: '1px solid var(--adwaita-border)',
      }}>
        <button className="btn btn-secondary" onClick={onClose}>
          {t('share.cancel')}
        </button>
      </div>
    </div>
  );
}