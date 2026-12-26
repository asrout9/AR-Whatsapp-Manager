import React, { useEffect } from 'react';
import { createPortal } from 'react-dom';
import { invoke } from '@tauri-apps/api/core';

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  children: React.ReactNode;
  title?: string;
  size?: 'sm' | 'md' | 'lg' | 'xl' | 'full';
}

let activeModalCount = 0;

export function Modal({ isOpen, onClose, children, title, size = 'md' }: ModalProps) {
  useEffect(() => {
    if (!isOpen) return;

    activeModalCount++;
    if (activeModalCount === 1) {
      invoke('set_webviews_hidden', { hidden: true }).catch((err) =>
        console.error('Failed to hide webview for modal:', err)
      );
    }

    return () => {
      activeModalCount = Math.max(0, activeModalCount - 1);
      if (activeModalCount === 0) {
        invoke('set_webviews_hidden', { hidden: false }).catch((err) =>
          console.error('Failed to restore webview after modal:', err)
        );
      }
    };
  }, [isOpen]);

  if (!isOpen) return null;

  const sizeStyles: Record<NonNullable<ModalProps['size']>, React.CSSProperties> = {
    sm: { maxWidth: '400px' },
    md: { maxWidth: '560px' },
    lg: { maxWidth: '720px' },
    xl: { maxWidth: '960px' },
    full: { maxWidth: '100%', width: '100%', height: '100%', maxHeight: '100%' },
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') onClose();
  };

  const handleBackdropClick = (e: React.MouseEvent) => {
    if (e.target === e.currentTarget) onClose();
  };

  const modalContent = (
    <div
      className="modal-backdrop"
      onClick={handleBackdropClick}
      style={{
        position: 'fixed',
        inset: 0,
        backgroundColor: 'rgba(0, 0, 0, 0.4)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 'var(--adwaita-space-4)',
        zIndex: 'var(--adwaita-z-modal-backdrop)',
        animation: 'fadeIn var(--adwaita-duration-fast) var(--adwaita-easing)',
        overflow: 'auto',
      }}
    >
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby={title ? 'modal-title' : undefined}
        onKeyDown={handleKeyDown}
        style={{
          backgroundColor: 'var(--adwaita-card-bg)',
          border: '1px solid var(--adwaita-card-border)',
          borderRadius: 'var(--adwaita-radius-xl)',
          boxShadow: 'var(--adwaita-shadow-lg)',
          width: '100%',
          maxHeight: '90vh',
          overflow: 'hidden',
          display: 'flex',
          flexDirection: 'column',
          animation: 'scaleIn var(--adwaita-duration-normal) var(--adwaita-easing-emphasized)',
          ...sizeStyles[size],
        }}
      >
        {title && (
          <div className="modal-header" style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: 'var(--adwaita-space-4) var(--adwaita-space-5)',
            borderBottom: '1px solid var(--adwaita-border)',
            flexShrink: 0,
          }}>
            <h2 id="modal-title" style={{
              fontSize: 'var(--adwaita-font-size-xl)',
              fontWeight: 'var(--adwaita-font-weight-bold)',
              color: 'var(--adwaita-text)',
              margin: 0,
            }}>
              {title}
            </h2>
            <button
              className="btn btn-icon btn-icon-md btn-flat"
              onClick={onClose}
              aria-label="Close"
            >
              <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
                <path d="M5 5l10 10M15 5l-10 10" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
              </svg>
            </button>
          </div>
        )}
        
        <div className="modal-content" style={{
          flex: 1,
          overflow: 'auto',
          padding: title ? 'var(--adwaita-space-5)' : 'var(--adwaita-space-4)',
        }}>
          {children}
        </div>
      </div>
    </div>
  );

  return createPortal(modalContent, document.body);
}