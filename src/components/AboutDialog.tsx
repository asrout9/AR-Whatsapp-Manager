import { useTranslation } from 'react-i18next';
import { AppIcon } from './AppIcon';

export function AboutDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();

  return (
    <div className="about-dialog" style={{ maxWidth: '480px' }}>
      <div style={{ textAlign: 'center', marginBottom: 'var(--adwaita-space-6)' }}>
        <AppIcon size={84} style={{ display: 'inline-block', marginBottom: 'var(--adwaita-space-4)' }} />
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