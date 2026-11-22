import React from 'react';
import { useTranslation } from 'react-i18next';

const shortcuts = [
  { category: 'navigation', keys: [
    { key: 'Ctrl+1-9', description: 'shortcuts.switchAccount' },
    { key: 'Ctrl+Tab', description: 'shortcuts.nextAccount' },
    { key: 'Ctrl+Shift+Tab', description: 'shortcuts.prevAccount' },
    { key: 'Ctrl+K', description: 'shortcuts.quickSwitcher' },
    { key: 'Alt+Up/Down', description: 'shortcuts.switchAccount' },
  ]},
  { category: 'zoom', keys: [
    { key: 'Ctrl+=', description: 'shortcuts.zoomIn' },
    { key: 'Ctrl+-', description: 'shortcuts.zoomOut' },
    { key: 'Ctrl+0', description: 'shortcuts.zoomReset' },
    { key: 'Ctrl+Scroll', description: 'shortcuts.zoomIn/Out' },
  ]},
  { category: 'actions', keys: [
    { key: 'Ctrl+N', description: 'shortcuts.newAccount' },
    { key: 'Ctrl+,', description: 'shortcuts.settings' },
    { key: 'Ctrl+F', description: 'shortcuts.focusSearch' },
    { key: 'Escape', description: 'Close dialogs/pickers' },
  ]},
];

export function KeyboardShortcutsDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();

  return (
    <div className="shortcuts-dialog">
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
        {shortcuts.map((group) => (
          <div key={group.category}>
            <h3 style={{
              fontSize: 'var(--adwaita-font-size-sm)',
              fontWeight: 'var(--adwaita-font-weight-bold)',
              color: 'var(--adwaita-text-secondary)',
              textTransform: 'uppercase',
              letterSpacing: '0.05em',
              marginBottom: 'var(--adwaita-space-3)',
            }}>
              {t(`shortcuts.${group.category}`)}
            </h3>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-2)' }}>
              {group.keys.map(({ key, description }) => (
                <div key={key} style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 'var(--adwaita-space-4)',
                  padding: 'var(--adwaita-space-2) 0',
                }}>
                  <kbd style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    minWidth: '80px',
                    padding: 'var(--adwaita-space-1) var(--adwaita-space-3)',
                    fontSize: 'var(--adwaita-font-size-sm)',
                    fontFamily: 'var(--adwaita-font-mono)',
                    fontWeight: 'var(--adwaita-font-weight-medium)',
                    color: 'var(--adwaita-text)',
                    backgroundColor: 'var(--adwaita-bg)',
                    border: '1px solid var(--adwaita-border)',
                    borderRadius: 'var(--adwaita-radius-sm)',
                    boxShadow: '0 1px 0 var(--adwaita-border-alt)',
                  }}>
                    {key.split('+').map((k, i) => (
                      <React.Fragment key={i}>
                        {i > 0 && <span style={{ margin: '0 var(--adwaita-space-1)', color: 'var(--adwaita-text-tertiary)' }}>+</span>}
                        <span>{k}</span>
                      </React.Fragment>
                    ))}
                  </kbd>
                  <span style={{ color: 'var(--adwaita-text)', flex: 1 }}>{t(description)}</span>
                </div>
              ))}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}