import React from 'react';
import { useTranslation } from 'react-i18next';

export function AboutDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();

  return (
    <div className="about-dialog" style={{ maxWidth: '480px' }}>
      <div style={{ textAlign: 'center', marginBottom: 'var(--adwaita-space-6)' }}>
        <svg width="96" height="96" viewBox="0 0 96 96" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ marginBottom: 'var(--adwaita-space-4)' }}>
          <circle cx="48" cy="48" r="42" stroke="var(--adwaita-accent-bg)" strokeWidth="3" strokeDasharray="8 4" />
          <path d="M24 54c0-19.878 16.122-36 36-36h24c13.255 0 24 10.745 24 24v12H24v-12z" fill="var(--adwaita-accent-bg)" />
          <path d="M60 42c0-13.255 10.745-24 24-24h12v36H72c-13.255 0-24-10.745-24-24z" fill="var(--adwaita-accent-bg)" />
        </svg>
        <h1 style={{ fontSize: 'var(--adwaita-font-size-2xl)', fontWeight: 'var(--adwaita-font-weight-bold)', marginBottom: 'var(--adwaita-space-1)' }}>
          AR WhatsApp Manager
        </h1>
        <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-2)' }}>
          {t('about.version')}: 0.1.0
        </p>
      </div>

      <div className="divider" style={{ marginBottom: 'var(--adwaita-space-4)' }} />

      <p style={{ marginBottom: 'var(--adwaita-space-4)', lineHeight: 1.6 }}>
        {t('about.description')}
      </p>

      <div className="divider" style={{ marginBottom: 'var(--adwaita-space-4)' }} />

      <div style={{ backgroundColor: 'var(--adwaita-bg)', border: '1px solid var(--adwaita-border)', borderRadius: 'var(--adwaita-radius-md)', padding: 'var(--adwaita-space-3)', marginBottom: 'var(--adwaita-space-4)' }}>
        <p style={{ fontSize: 'var(--adwaita-font-size-sm)', fontWeight: 'var(--adwaita-font-weight-medium)', color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-2)' }}>
          {t('about.disclaimer')}
        </p>
        <p style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text)', lineHeight: 1.5, margin: 0 }}>
          {t('about.disclaimer')}
        </p>
      </div>

      <div style={{ display: 'flex', gap: 'var(--adwaita-space-2)', justifyContent: 'center', flexWrap: 'wrap' }}>
        <button className="btn btn-secondary" onClick={() => window.open('https://github.com/ar-whatsapp-manager', '_blank')}>
          {t('about.website')}
        </button>
        <button className="btn btn-secondary" onClick={() => window.open('https://github.com/ar-whatsapp-manager/issues', '_blank')}>
          {t('about.reportIssue')}
        </button>
        <button className="btn btn-primary" onClick={onClose}>
          {t('dialogs.ok')}
        </button>
      </div>
    </div>
  );
}