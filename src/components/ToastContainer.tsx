import React from 'react';
import { Toast } from '../store';

interface ToastContainerProps {
  toasts: Toast[];
  onDismiss: (id: string) => void;
  sidebarWidth?: number;
}

export function ToastContainer({ toasts, onDismiss, sidebarWidth = 260 }: ToastContainerProps) {
  if (toasts.length === 0) return null;

  return (
    <div className="toast-container" style={{
      position: 'fixed',
      bottom: 'var(--adwaita-space-3)',
      left: 'var(--adwaita-space-3)',
      display: 'flex',
      flexDirection: 'column',
      gap: 'var(--adwaita-space-2)',
      zIndex: 'var(--adwaita-z-toast)',
      pointerEvents: 'none',
      width: `${Math.max(220, Math.min(380, sidebarWidth - 24))}px`,
    }}>
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} onDismiss={onDismiss} />
      ))}
    </div>
  );
}

function ToastItem({ toast, onDismiss }: { toast: Toast; onDismiss: (id: string) => void }) {
  React.useEffect(() => {
    if (toast.duration !== 0) {
      const timer = setTimeout(() => onDismiss(toast.id), toast.duration ?? 5000);
      return () => clearTimeout(timer);
    }
  }, [toast, onDismiss]);

  const typeStyles: Record<Toast['type'], React.CSSProperties> = {
    info: { borderLeftColor: 'var(--adwaita-accent-bg)' },
    success: { borderLeftColor: 'var(--adwaita-success-bg)' },
    warning: { borderLeftColor: 'var(--adwaita-warning-bg)' },
    error: { borderLeftColor: 'var(--adwaita-error-bg)' },
  };

  const iconStyles: Record<Toast['type'], React.ReactNode> = {
    info: (
      <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
        <path d="M10 6h.01M10 10v6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      </svg>
    ),
    success: (
      <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
        <path d="M6 10l3 3 5-5" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    ),
    warning: (
      <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M10 3l8 14H2z" stroke="currentColor" strokeWidth="1.5" />
        <path d="M10 8h.01M10 12v4" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      </svg>
    ),
    error: (
      <svg width="20" height="20" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="10" cy="10" r="9" stroke="currentColor" strokeWidth="1.5" />
        <path d="M7 7l6 6M13 7l-6 6" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      </svg>
    ),
  };

  return (
    <div className="toast" style={{
      display: 'flex',
      gap: 'var(--adwaita-space-2)',
      padding: 'var(--adwaita-space-3) var(--adwaita-space-4)',
      backgroundColor: 'var(--adwaita-card-bg)',
      border: '1px solid var(--adwaita-card-border)',
      borderRadius: 'var(--adwaita-radius-lg)',
      boxShadow: 'var(--adwaita-shadow-lg)',
      pointerEvents: 'auto',
      borderLeftWidth: '4px',
      ...typeStyles[toast.type],
      animation: 'fadeIn var(--adwaita-duration-normal) var(--adwaita-easing)',
    }}>
      <div style={{
        flexShrink: 0,
        color: toast.type === 'info' ? 'var(--adwaita-accent-bg)' :
               toast.type === 'success' ? 'var(--adwaita-success-bg)' :
               toast.type === 'warning' ? 'var(--adwaita-warning-bg)' :
               'var(--adwaita-error-bg)',
      }}>
        {iconStyles[toast.type]}
      </div>
      
      <div className="toast-content" style={{ flex: 1, minWidth: 0 }}>
        <div className="toast-title" style={{
          fontWeight: 'var(--adwaita-font-weight-medium)',
          color: 'var(--adwaita-text)',
          marginBottom: toast.message ? 'var(--adwaita-space-1)' : 0,
          overflowWrap: 'anywhere',
        }}>
          {toast.title}
        </div>
        {toast.message && (
          <div className="toast-message" style={{
            fontSize: 'var(--adwaita-font-size-sm)',
            color: 'var(--adwaita-text-secondary)',
            lineHeight: 1.4,
            overflowWrap: 'anywhere',
          }}>
            {toast.message}
          </div>
        )}
        {toast.action && (
          <button
            className="btn btn-flat btn-sm"
            onClick={() => {
              toast.action?.onClick();
              onDismiss(toast.id);
            }}
            style={{
              marginTop: 'var(--adwaita-space-2)',
              padding: 'var(--adwaita-space-1) var(--adwaita-space-2)',
              fontSize: 'var(--adwaita-font-size-sm)',
              color: 'var(--adwaita-accent-bg)',
            }}
          >
            {toast.action.label}
          </button>
        )}
      </div>
      
      <button
        className="btn btn-icon btn-icon-sm btn-flat"
        onClick={() => onDismiss(toast.id)}
        aria-label="Dismiss"
        style={{
          flexShrink: 0,
          color: 'var(--adwaita-text-tertiary)',
          padding: 'var(--adwaita-space-1)',
        }}
      >
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
        </svg>
      </button>
    </div>
  );
}