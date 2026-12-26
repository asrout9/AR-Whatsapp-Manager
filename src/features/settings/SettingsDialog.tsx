import React, { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from '../../store';

export function SettingsDialog({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const { settings, setSettings } = useStore();
  const [activeTab, setActiveTab] = useState('appearance');
  const [modifiedSettings, setModifiedSettings] = useState(settings);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    invoke<any>('get_settings')
      .then((s) => {
        if (s) {
          setSettings(s);
          setModifiedSettings(s);
        }
      })
      .catch((err) => console.error('Failed to load settings in dialog:', err));
  }, []);

  const tabs = [
    { id: 'appearance', label: t('settings.appearance'), icon: '🎨' },
    { id: 'content', label: t('settings.content'), icon: '📱' },
    { id: 'notifications', label: t('settings.notifications'), icon: '🔔' },
    { id: 'privacy', label: t('settings.privacy'), icon: '🔒' },
    { id: 'behavior', label: t('settings.behavior'), icon: '⚙️' },
    { id: 'performance', label: t('settings.performance'), icon: '⚡' },
    { id: 'advanced', label: t('settings.advanced'), icon: '🔧' },
  ];

  const handleSave = async () => {
    setSaving(true);
    try {
      await invoke('update_settings', { request: modifiedSettings });
      setSettings(modifiedSettings);
      if (modifiedSettings.appearance?.theme) {
        const t = modifiedSettings.appearance.theme.toLowerCase();
        if (t === 'light' || t === 'dark' || t === 'system') {
          useStore.getState().setTheme(t);
        }
      }
      onClose();
    } catch (error) {
      console.error('Failed to save settings:', error);
    } finally {
      setSaving(false);
    }
  };

  const handleChange = (key: string, value: any) => {
    setModifiedSettings(prev => ({ ...prev, [key]: value }));
  };

  return (
    <div className="settings-dialog">
      <div className="settings-container" style={{
        display: 'flex',
        height: '100%',
        maxHeight: '600px',
      }}>
        {/* Sidebar */}
        <nav className="settings-sidebar" style={{
          width: '200px',
          flexShrink: 0,
          borderRight: '1px solid var(--adwaita-border)',
          padding: 'var(--adwaita-space-3)',
          overflowY: 'auto',
        }}>
          <ul style={{ listStyle: 'none', padding: 0, margin: 0, display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
            {tabs.map((tab) => (
              <li key={tab.id}>
                <button
                  onClick={() => setActiveTab(tab.id)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 'var(--adwaita-space-2)',
                    width: '100%',
                    padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
                    borderRadius: 'var(--adwaita-radius-md)',
                    border: 'none',
                    backgroundColor: activeTab === tab.id ? 'var(--adwaita-sidebar-row-active)' : 'transparent',
                    color: activeTab === tab.id ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-text)',
                    fontSize: 'var(--adwaita-font-size-base)',
                    fontWeight: activeTab === tab.id ? 'var(--adwaita-font-weight-medium)' : 'var(--adwaita-font-weight-normal)',
                    cursor: 'pointer',
                    textAlign: 'left',
                    transition: 'background-color var(--adwaita-duration-fast), color var(--adwaita-duration-fast)',
                  }}
                >
                  <span>{tab.icon}</span>
                  <span>{tab.label}</span>
                </button>
              </li>
            ))}
          </ul>
        </nav>

        {/* Content */}
        <div className="settings-content" style={{
          flex: 1,
          padding: 'var(--adwaita-space-5)',
          overflowY: 'auto',
        }}>
          {activeTab === 'appearance' && <AppearanceSettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'content' && <ContentSettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'notifications' && <NotificationSettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'privacy' && <PrivacySettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'behavior' && <BehaviorSettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'performance' && <PerformanceSettings settings={modifiedSettings} onChange={handleChange} />}
          {activeTab === 'advanced' && <AdvancedSettings settings={modifiedSettings} onChange={handleChange} />}
        </div>
      </div>

      <div className="settings-footer" style={{
        display: 'flex',
        justifyContent: 'flex-end',
        gap: 'var(--adwaita-space-2)',
        padding: 'var(--adwaita-space-4) var(--adwaita-space-5)',
        borderTop: '1px solid var(--adwaita-border)',
        flexShrink: 0,
      }}>
        <button className="btn btn-secondary" onClick={onClose} disabled={saving}>
          {t('dialogs.cancel')}
        </button>
        <button className="btn btn-primary" onClick={handleSave} disabled={saving}>
          {saving ? t('dialogs.ok') + '...' : t('dialogs.ok')}
        </button>
      </div>
    </div>
  );
}

function AppearanceSettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();
  const currentTheme = (settings.appearance?.theme || 'system').toLowerCase();

  const themeOptions = [
    { id: 'system', label: t('settings.themeSystem') || 'System', icon: '🖥️', desc: 'Follow system style' },
    { id: 'light', label: t('settings.themeLight') || 'Light', icon: '☀️', desc: 'Light appearance' },
    { id: 'dark', label: t('settings.themeDark') || 'Dark', icon: '🌙', desc: 'Dark appearance' },
  ];

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title={t('settings.theme')}>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 'var(--adwaita-space-3)' }}>
          {themeOptions.map((item) => {
            const isSelected = currentTheme === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onChange('appearance', { ...settings.appearance, theme: item.id })}
                style={{
                  display: 'flex',
                  flexDirection: 'column',
                  alignItems: 'center',
                  gap: 'var(--adwaita-space-2)',
                  padding: 'var(--adwaita-space-4) var(--adwaita-space-3)',
                  borderRadius: 'var(--adwaita-radius-lg)',
                  border: isSelected ? '2px solid var(--adwaita-accent-bg)' : '1px solid var(--adwaita-border)',
                  backgroundColor: isSelected ? 'var(--adwaita-sidebar-row-active)' : 'var(--adwaita-card-bg)',
                  color: 'var(--adwaita-text)',
                  cursor: 'pointer',
                  transition: 'all var(--adwaita-duration-fast)',
                  boxShadow: isSelected ? '0 0 0 1px var(--adwaita-accent-bg)' : 'var(--adwaita-shadow-sm)',
                }}
              >
                <span style={{ fontSize: '1.75rem' }}>{item.icon}</span>
                <span style={{ fontWeight: isSelected ? 'var(--adwaita-font-weight-bold)' : 'var(--adwaita-font-weight-medium)', fontSize: 'var(--adwaita-font-size-base)' }}>
                  {item.label}
                </span>
                <span style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text-secondary)', textAlign: 'center' }}>
                  {item.desc}
                </span>
              </button>
            );
          })}
        </div>
      </SettingGroup>

      <SettingGroup title={t('settings.uiScale')}>
        <SliderSetting
          label={t('settings.uiScale')}
          value={settings.appearance?.uiScale || 1.0}
          min={0.75}
          max={2.0}
          step={0.25}
          format={(v) => `${Math.round(v * 100)}%`}
          onChange={(v) => onChange('appearance', { ...settings.appearance, uiScale: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.sidebarWidth')}>
        <SliderSetting
          label={t('settings.sidebarWidth')}
          value={settings.appearance?.sidebarWidth || 260}
          min={64}
          max={420}
          step={8}
          format={(v) => `${v}px`}
          onChange={(v) => onChange('appearance', { ...settings.appearance, sidebarWidth: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.sidebarDensity')}>
        <SelectSetting
          label={t('settings.sidebarDensity')}
          value={settings.appearance?.sidebarDensity || 'comfortable'}
          options={[
            { value: 'compact', label: t('settings.densityCompact') },
            { value: 'comfortable', label: t('settings.densityComfortable') },
          ]}
          onChange={(v) => onChange('appearance', { ...settings.appearance, sidebarDensity: v })}
        />
      </SettingGroup>

      <SettingGroup title="Options">
        <ToggleSetting
          label={t('settings.showAccountNames')}
          value={settings.appearance?.showAccountNames ?? true}
          onChange={(v) => onChange('appearance', { ...settings.appearance, showAccountNames: v })}
        />
        <ToggleSetting
          label={t('settings.reducedMotion')}
          value={settings.appearance?.reducedMotion ?? false}
          onChange={(v) => onChange('appearance', { ...settings.appearance, reducedMotion: v })}
        />
        <ToggleSetting
          label={t('settings.followSystemTheme')}
          value={settings.appearance?.followSystemTheme ?? true}
          onChange={(v) => onChange('appearance', { ...settings.appearance, followSystemTheme: v })}
        />
        <ToggleSetting
          label={t('settings.followSystemAccent')}
          value={settings.appearance?.followSystemAccent ?? true}
          onChange={(v) => onChange('appearance', { ...settings.appearance, followSystemAccent: v })}
        />
      </SettingGroup>
    </div>
  );
}

function ContentSettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title={t('settings.defaultZoom')}>
        <SliderSetting
          label={t('settings.defaultZoom')}
          value={settings.content?.defaultZoom || 1.0}
          min={0.5}
          max={3.0}
          step={0.1}
          format={(v) => `${Math.round(v * 100)}%`}
          onChange={(v) => onChange('content', { ...settings.content, defaultZoom: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.fontSizeScaling')}>
        <SliderSetting
          label={t('settings.fontSizeScaling')}
          value={settings.content?.fontSizeScaling || 1.0}
          min={0.8}
          max={1.5}
          step={0.05}
          format={(v) => `${Math.round(v * 100)}%`}
          onChange={(v) => onChange('content', { ...settings.content, fontSizeScaling: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.spellcheckLanguages')}>
        <TextInputSetting
          label={t('settings.spellcheckLanguages')}
          value={(settings.content?.spellcheckLanguages || ['en-US']).join(', ')}
          placeholder="en-US, es-ES, fr-FR"
          onChange={(v) => onChange('content', { ...settings.content, spellcheckLanguages: v.split(',').map(s => s.trim()) })}
        />
      </SettingGroup>
    </div>
  );
}

function NotificationSettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title="General">
        <ToggleSetting
          label={t('settings.enabled')}
          value={settings.notifications?.enabled ?? true}
          onChange={(v) => onChange('notifications', { ...settings.notifications, enabled: v })}
        />
        <ToggleSetting
          label={t('settings.showPreview')}
          value={settings.notifications?.showPreview ?? true}
          onChange={(v) => onChange('notifications', { ...settings.notifications, showPreview: v })}
        />
        <ToggleSetting
          label={t('settings.showSender')}
          value={settings.notifications?.showSender ?? true}
          onChange={(v) => onChange('notifications', { ...settings.notifications, showSender: v })}
        />
        <ToggleSetting
          label={t('settings.sound')}
          value={settings.notifications?.soundEnabled ?? true}
          onChange={(v) => onChange('notifications', { ...settings.notifications, soundEnabled: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.dndSchedule')}>
        <ToggleSetting
          label="Enable Do Not Disturb schedule"
          value={settings.notifications?.dndSchedule?.enabled ?? false}
          onChange={(v) => onChange('notifications', { 
            ...settings.notifications, 
            dndSchedule: { ...settings.notifications.dndSchedule, enabled: v } 
          })}
        />
        
        {settings.notifications?.dndSchedule?.enabled && (
          <>
            <TextInputSetting
              label={t('settings.dndSchedule.startTime') || 'Start time'}
              value={settings.notifications.dndSchedule.startTime || '22:00'}
              placeholder="HH:MM"
              onChange={(v) => onChange('notifications', { 
                ...settings.notifications, 
                dndSchedule: { ...settings.notifications.dndSchedule, startTime: v } 
              })}
            />
            <TextInputSetting
              label={t('settings.dndSchedule.endTime') || 'End time'}
              value={settings.notifications.dndSchedule.endTime || '07:00'}
              placeholder="HH:MM"
              onChange={(v) => onChange('notifications', { 
                ...settings.notifications, 
                dndSchedule: { ...settings.notifications.dndSchedule, endTime: v } 
              })}
            />
          </>
        )}
      </SettingGroup>
    </div>
  );
}

function PrivacySettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();
  const [newPin, setNewPin] = useState('');
  const [confirmPin, setConfirmPin] = useState('');

  const handleSetPin = async () => {
    if (newPin !== confirmPin) {
      useStore.getState().addToast({
        type: 'warning',
        title: 'App Lock',
        message: 'PINs do not match.',
      });
      return;
    }
    if (newPin.length < 4) {
      useStore.getState().addToast({
        type: 'warning',
        title: 'App Lock',
        message: 'PIN must be at least 4 characters.',
      });
      return;
    }
    try {
      await invoke('set_app_lock', { pin: newPin });
      setNewPin('');
      setConfirmPin('');
      onChange('privacy', { ...settings.privacy, appLockEnabled: true });
    } catch (error) {
      console.error('Failed to set PIN:', error);
    }
  };

  const handleRemovePin = async () => {
    try {
      await invoke('remove_app_lock');
      onChange('privacy', { ...settings.privacy, appLockEnabled: false });
    } catch (error) {
      console.error('Failed to remove PIN:', error);
    }
  };

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title={t('settings.appLock')}>
        {settings.privacy?.appLockEnabled ? (
          <>
            <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-3)' }}>
              App lock is enabled. Auto-locks after {settings.privacy.autoLockTimeoutMinutes} minutes.
            </p>
            <button className="btn btn-secondary" onClick={handleRemovePin}>
              {t('account.delete')} App Lock
            </button>
          </>
        ) : (
          <>
            <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: 'var(--adwaita-space-3)' }}>
              Set a PIN to lock the app when not in use.
            </p>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-2)', maxWidth: '300px' }}>
              <input
                type="password"
                value={newPin}
                onChange={(e) => setNewPin(e.target.value)}
                placeholder="New PIN (min 4 chars)"
                className="input"
              />
              <input
                type="password"
                value={confirmPin}
                onChange={(e) => setConfirmPin(e.target.value)}
                placeholder="Confirm PIN"
                className="input"
              />
              <button className="btn btn-primary" onClick={handleSetPin} disabled={newPin.length < 4 || newPin !== confirmPin}>
                Set PIN
              </button>
            </div>
          </>
        )}
      </SettingGroup>

      <SettingGroup title="Options">
        <SliderSetting
          label={t('settings.autoLockTimeout')}
          value={settings.privacy?.autoLockTimeoutMinutes || 15}
          min={1}
          max={120}
          step={1}
          format={(v) => `${v} min`}
          onChange={(v) => onChange('privacy', { ...settings.privacy, autoLockTimeoutMinutes: v })}
        />
        <ToggleSetting
          label={t('settings.blurOnUnfocus')}
          value={settings.privacy?.blurOnUnfocus ?? true}
          onChange={(v) => onChange('privacy', { ...settings.privacy, blurOnUnfocus: v })}
        />
        <ToggleSetting
          label={t('settings.hidePreviewsWhenLocked')}
          value={settings.privacy?.hidePreviewsWhenLocked ?? true}
          onChange={(v) => onChange('privacy', { ...settings.privacy, hidePreviewsWhenLocked: v })}
        />
      </SettingGroup>
    </div>
  );
}

function BehaviorSettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();
  const [protocolRegistered, setProtocolRegistered] = useState<boolean | null>(null);
  const [registeringProtocol, setRegisteringProtocol] = useState(false);

  useEffect(() => {
    invoke<boolean>('is_protocol_handler_registered')
      .then((res) => setProtocolRegistered(res))
      .catch(() => setProtocolRegistered(null));
  }, []);

  const handleRegisterProtocol = async () => {
    setRegisteringProtocol(true);
    try {
      const ok = await invoke<boolean>('register_protocol_handler');
      setProtocolRegistered(ok);
      useStore.getState().addToast({
        type: ok ? 'success' : 'warning',
        title: ok ? 'Browser link handler registered' : 'Could not register handler',
        message: ok ? 'whatsapp:// links from browsers will now open in this app.' : undefined,
        duration: 4000,
      });
    } catch (error) {
      console.error('register_protocol_handler failed:', error);
    } finally {
      setRegisteringProtocol(false);
    }
  };

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title="General">
        <ToggleSetting
          label={t('settings.startOnLogin')}
          value={settings.behavior?.startOnLogin ?? false}
          onChange={(v) => onChange('behavior', { ...settings.behavior, startOnLogin: v })}
        />
        <ToggleSetting
          label={t('settings.runInBackground')}
          value={settings.behavior?.runInBackgroundOnClose ?? true}
          onChange={(v) => onChange('behavior', { ...settings.behavior, runInBackgroundOnClose: v })}
        />
        <ToggleSetting
          label={t('settings.startMinimized')}
          value={settings.behavior?.startMinimized ?? false}
          onChange={(v) => onChange('behavior', { ...settings.behavior, startMinimized: v })}
        />
      </SettingGroup>

      <SettingGroup title="Links & Downloads">
        <SelectSetting
          label={t('settings.openLinksIn')}
          value={settings.behavior?.openLinksIn || 'systemBrowser'}
          options={[
            { value: 'systemBrowser', label: t('settings.openLinksSystem') },
            { value: 'currentAccount', label: t('settings.openLinksCurrent') },
          ]}
          onChange={(v) => onChange('behavior', { ...settings.behavior, openLinksIn: v })}
        />
        <div
          className="setting-row"
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 'var(--adwaita-space-3)',
            padding: 'var(--adwaita-space-2) 0',
          }}
        >
          <div style={{ display: 'flex', flexDirection: 'column', gap: '2px' }}>
            <span style={{ color: 'var(--adwaita-text)', fontWeight: 'var(--adwaita-font-weight-medium)' }}>
              Open WhatsApp links from browser (whatsapp://)
            </span>
            <span style={{ color: 'var(--adwaita-text-secondary)', fontSize: 'var(--adwaita-font-size-sm)' }}>
              {protocolRegistered === null
                ? 'Checking registration...'
                : protocolRegistered
                  ? 'Registered as the handler for whatsapp:// and wa:// links'
                  : 'Not currently registered as the default handler'}
            </span>
          </div>
          <button
            type="button"
            className={protocolRegistered ? 'btn btn-secondary' : 'btn btn-primary'}
            onClick={handleRegisterProtocol}
            disabled={registeringProtocol}
          >
            {registeringProtocol ? 'Registering...' : protocolRegistered ? 'Re-register' : 'Set as Default'}
          </button>
        </div>
      </SettingGroup>
    </div>
  );
}

function PerformanceSettings({ settings, onChange }: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title={t('settings.warmupPolicy')}>
        <SelectSetting
          label={t('settings.warmupPolicy')}
          value={settings.performance?.warmupPolicy || 'lastActiveOnly'}
          options={[
            { value: 'none', label: t('settings.warmupNone') },
            { value: 'lastActiveOnly', label: t('settings.warmupLastActive') },
            { value: 'allAccounts', label: t('settings.warmupAll') },
          ]}
          onChange={(v) => onChange('performance', { ...settings.performance, warmupPolicy: v })}
        />
      </SettingGroup>

      <SettingGroup title={t('settings.idleHibernationTimeout')}>
        <SliderSetting
          label={t('settings.idleHibernationTimeout')}
          value={settings.performance?.idleHibernationTimeoutMinutes || 30}
          min={5}
          max={240}
          step={5}
          format={(v) => `${v} min`}
          onChange={(v) => onChange('performance', { ...settings.performance, idleHibernationTimeoutMinutes: v })}
        />
      </SettingGroup>

      <SettingGroup title="Options">
        <ToggleSetting
          label={t('settings.hardwareAcceleration')}
          value={settings.performance?.hardwareAcceleration ?? true}
          onChange={(v) => onChange('performance', { ...settings.performance, hardwareAcceleration: v })}
        />
      </SettingGroup>
    </div>
  );
}

function AdvancedSettings(_props: { settings: any; onChange: (key: string, value: any) => void }) {
  const { t } = useTranslation();
  const [showResetConfirm, setShowResetConfirm] = useState(false);

  const handleOpenDataFolder = async () => {
    await invoke('open_data_folder');
  };

  const handleExportLogs = async () => {
    const logs = await invoke<string>('export_logs');
    // Download as file
    const blob = new Blob([logs], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `ar-whatsapp-manager-logs-${Date.now()}.txt`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="settings-section" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-6)' }}>
      <SettingGroup title={t('settings.diagnostics')}>
        <button className="btn btn-secondary" onClick={handleExportLogs} style={{ width: '100%', justifyContent: 'flex-start' }}>
          📋 {t('settings.diagnostics')} - Export Logs
        </button>
      </SettingGroup>

      <SettingGroup title="Data">
        <button className="btn btn-secondary" onClick={handleOpenDataFolder} style={{ width: '100%', justifyContent: 'flex-start' }}>
          📁 {t('settings.openDataFolder')}
        </button>
      </SettingGroup>

      <SettingGroup title="Danger Zone">
        {showResetConfirm ? (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-2)', padding: 'var(--adwaita-space-3)', border: '1px solid var(--adwaita-error-bg)', borderRadius: 'var(--adwaita-radius-md)' }}>
            <p style={{ margin: 0, fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-error-bg)', fontWeight: 'bold' }}>
              Are you sure? This will delete all settings and local accounts!
            </p>
            <div style={{ display: 'flex', gap: 'var(--adwaita-space-2)' }}>
              <button
                className="btn btn-destructive"
                onClick={() => {
                  setShowResetConfirm(false);
                  invoke('reset_settings');
                }}
              >
                Yes, Reset All
              </button>
              <button className="btn btn-secondary" onClick={() => setShowResetConfirm(false)}>
                Cancel
              </button>
            </div>
          </div>
        ) : (
          <button className="btn btn-destructive" onClick={() => setShowResetConfirm(true)} style={{ width: '100%', justifyContent: 'flex-start' }}>
            🗑️ {t('settings.resetApp')}
          </button>
        )}
      </SettingGroup>
    </div>
  );
}

// Reusable setting components
function SettingGroup({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="setting-group" style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-3)' }}>
      <h3 style={{
        fontSize: 'var(--adwaita-font-size-sm)',
        fontWeight: 'var(--adwaita-font-weight-bold)',
        color: 'var(--adwaita-text-secondary)',
        textTransform: 'uppercase',
        letterSpacing: '0.05em',
        margin: 0,
      }}>
        {title}
      </h3>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-3)' }}>
        {children}
      </div>
    </div>
  );
}

function ToggleSetting({ label, value, onChange }: { label: string; value: boolean; onChange: (value: boolean) => void }) {
  return (
    <label style={{
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'space-between',
      cursor: 'pointer',
      gap: 'var(--adwaita-space-3)',
      padding: 'var(--adwaita-space-2) 0',
    }}>
      <span style={{ color: 'var(--adwaita-text)' }}>{label}</span>
      <button
        role="switch"
        aria-checked={value}
        onClick={() => onChange(!value)}
        style={{
          position: 'relative',
          width: '44px',
          height: '26px',
          borderRadius: '13px',
          border: 'none',
          backgroundColor: value ? 'var(--adwaita-accent-bg)' : 'var(--adwaita-border)',
          cursor: 'pointer',
          transition: 'background-color var(--adwaita-duration-fast)',
        }}
      >
        <span style={{
          position: 'absolute',
          top: '2px',
          left: value ? '24px' : '2px',
          width: '22px',
          height: '22px',
          borderRadius: '50%',
          backgroundColor: 'white',
          boxShadow: '0 1px 3px rgba(0,0,0,0.2)',
          transition: 'left var(--adwaita-duration-fast) var(--adwaita-easing)',
        }} />
      </button>
    </label>
  );
}

function SliderSetting({ label, value, min, max, step, format, onChange }: { 
  label: string; 
  value: number; 
  min: number; 
  max: number; 
  step: number; 
  format: (v: number) => string; 
  onChange: (value: number) => void;
}) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-2)' }}>
      <label style={{
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        cursor: 'pointer',
      }}>
        <span>{label}</span>
        <span style={{ 
          fontSize: 'var(--adwaita-font-size-sm)', 
          fontWeight: 'var(--adwaita-font-weight-medium)',
          fontVariantNumeric: 'tabular-nums',
          color: 'var(--adwaita-text-secondary)',
          minWidth: '60px',
          textAlign: 'right',
        }}>
          {format(value)}
        </span>
      </label>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        style={{
          width: '100%',
          accentColor: 'var(--adwaita-accent-bg)',
        }}
      />
    </div>
  );
}

function SelectSetting({ label, value, options, onChange }: { 
  label: string; 
  value: string; 
  options: { value: string; label: string }[]; 
  onChange: (value: string) => void;
}) {
  const normVal = (value || '').toLowerCase();
  const matched = options.find((o) => o.value.toLowerCase() === normVal);
  const currentValue = matched ? matched.value : (options[0]?.value || '');

  return (
    <label style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
      <span style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text-secondary)' }}>{label}</span>
      <select
        value={currentValue}
        onChange={(e) => onChange(e.target.value)}
        className="input"
        style={{ padding: 'var(--adwaita-space-2) var(--adwaita-space-3)' }}
      >
        {options.map((opt) => (
          <option key={opt.value} value={opt.value}>{opt.label}</option>
        ))}
      </select>
    </label>
  );
}

function TextInputSetting({ label, value, placeholder, onChange }: { 
  label: string; 
  value: string; 
  placeholder: string; 
  onChange: (value: string) => void;
}) {
  return (
    <label style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
      <span style={{ fontSize: 'var(--adwaita-font-size-sm)', color: 'var(--adwaita-text-secondary)' }}>{label}</span>
      <input
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        className="input"
      />
    </label>
  );
}