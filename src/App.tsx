import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useStore } from './store';
import { Sidebar } from './features/sidebar/Sidebar';
import { AccountView } from './features/accounts/AccountView';
import { HeaderBar } from './components/HeaderBar';
import { ToastContainer } from './components/ToastContainer';
import { Modal } from './components/Modal';
import { QuickSwitcher } from './features/sidebar/QuickSwitcher';
import { SettingsDialog } from './features/settings/SettingsDialog';
import { AboutDialog } from './components/AboutDialog';
import { KeyboardShortcutsDialog } from './components/KeyboardShortcutsDialog';
import { SharePicker } from './features/share/SharePicker';
import { CreateAccountDialog } from './features/accounts/CreateAccountDialog';
import { AppIcon } from './components/AppIcon';

function App() {
  const {
    accounts,
    activeAccountId,
    sidebarWidth,
    setSidebarWidth,
    setActiveAccount,
    showSettings,
    setShowSettings,
    showAbout,
    setShowAbout,
    showKeyboardShortcuts,
    setShowKeyboardShortcuts,
    showQuickSwitcher,
    setShowQuickSwitcher,
    showSharePicker,
    setShowSharePicker,
    showCreateAccount,
    setShowCreateAccount,
    stagedFiles,
    theme,
    toasts,
  } = useStore();

  const [windowReady, setWindowReady] = useState(false);

  useEffect(() => {
    // Initialize Tauri
    const setupTauri = async () => {
      // Listen for account events from backend
      const unlistenTitle = await listen('account:title-changed', (event) => {
        const { accountId, title } = event.payload as { accountId: string; title: string };
        // Update unread count and session state in store
        useStore.getState().updateAccountFromTitle(accountId, title);
      });

      const unlistenNotification = await listen('account:notification', (event) => {
        const { accountId, notification } = event.payload as { accountId: string; notification: any };
        useStore.getState().addToast({
          type: 'info',
          title: `New message from ${accountId}`,
          message: notification.body,
          action: {
            label: 'Open',
            onClick: () => {
              useStore.getState().setActiveAccount(accountId);
              invoke('set_active_account', { accountId }).catch((e) =>
                console.error('set_active_account failed:', e),
              );
            },
          },
        });
      });

      const unlistenCrash = await listen('account:crash', (event) => {
        const { accountId } = event.payload as { accountId: string };
        useStore.getState().addToast({
          type: 'error',
          title: 'Account crashed',
          message: `Account ${accountId} crashed. Attempting recovery...`,
        });
      });

      const unlistenShare = await listen('share:staged', () => {
        setShowSharePicker(true);
      });

      const unlistenDownloadStarted = await listen('account:download-started', (event) => {
        const { fileName } = event.payload as {
          accountId: string;
          fileName: string;
          destination: string;
        };
        useStore.getState().addToast({
          type: 'info',
          title: 'Downloading file',
          message: fileName,
          duration: 3000,
        });
      });

      const unlistenDownloadFinished = await listen('account:download-finished', (event) => {
        const { fileName, path, success } = event.payload as {
          accountId: string;
          fileName: string;
          path: string | null;
          success: boolean;
        };
        if (success) {
          useStore.getState().addToast({
            type: 'success',
            title: 'Download complete',
            message: fileName,
            duration: 6000,
            action: {
              label: 'Show in Folder',
              onClick: () => {
                invoke('reveal_in_folder', { path: path ?? null }).catch((e) =>
                  console.error('reveal_in_folder failed:', e),
                );
              },
            },
          });
        } else {
          useStore.getState().addToast({
            type: 'error',
            title: 'Download failed',
            message: fileName,
            duration: 6000,
          });
        }
      });

      const unlistenActiveChanged = await listen('app:active-account-changed', (event) => {
        const { accountId } = event.payload as { accountId: string };
        useStore.getState().setActiveAccount(accountId);
      });

      const unlistenDeepLinkOpened = await listen('app:deep-link-opened', (event) => {
        const { accountName } = event.payload as { accountName: string };
        useStore.getState().addToast({
          type: 'info',
          title: 'Opening WhatsApp link',
          message: `Opened in ${accountName}`,
          duration: 3500,
        });
      });

      const unlistenDeepLinkNoAccount = await listen('app:deep-link-no-account', () => {
        useStore.getState().addToast({
          type: 'warning',
          title: 'No WhatsApp account',
          message: 'Add a WhatsApp account first to open browser links.',
          duration: 6000,
          action: {
            label: 'Add Account',
            onClick: () => useStore.getState().setShowCreateAccount(true),
          },
        });
      });

      // Load settings
      try {
        const loadedSettings = await invoke<any>('get_settings');
        if (loadedSettings) {
          useStore.getState().setSettings(loadedSettings);
          const t = loadedSettings.appearance?.theme?.toLowerCase();
          if (t === 'dark' || t === 'light' || t === 'system') {
            useStore.getState().setTheme(t);
          }
        }
      } catch (error) {
        console.error('Failed to load settings:', error);
      }

      // Load accounts
      try {
        const accountList = await invoke<any[]>('list_accounts');
        useStore.getState().setAccounts(accountList);
        
        const activeId = await invoke<string | null>('get_active_account');
        if (activeId) {
          setActiveAccount(activeId);
        }
      } catch (error) {
        console.error('Failed to load accounts:', error);
      }

      setWindowReady(true);

      return () => {
        unlistenTitle();
        unlistenNotification();
        unlistenCrash();
        unlistenShare();
        unlistenDownloadStarted();
        unlistenDownloadFinished();
        unlistenActiveChanged();
        unlistenDeepLinkOpened();
        unlistenDeepLinkNoAccount();
      };
    };

    setupTauri();
  }, []);

  useEffect(() => {
    let active = true;

    const applyResolvedTheme = async () => {
      let resolvedTheme: 'dark' | 'light' = 'light';

      if (theme === 'system') {
        try {
          const sys = await invoke<string>('get_system_theme');
          if (sys === 'dark') {
            resolvedTheme = 'dark';
          } else if (sys === 'light') {
            resolvedTheme = 'light';
          }
        } catch {
          if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
            resolvedTheme = 'dark';
          }
        }
      } else {
        resolvedTheme = theme === 'dark' ? 'dark' : 'light';
      }

      if (active) {
        document.documentElement.setAttribute('data-theme', resolvedTheme);
        document.documentElement.setAttribute('data-theme-mode', theme);
      }
    };

    applyResolvedTheme();

    if (theme === 'system' && window.matchMedia) {
      const media = window.matchMedia('(prefers-color-scheme: dark)');
      const listener = () => applyResolvedTheme();
      media.addEventListener('change', listener);
      return () => {
        active = false;
        media.removeEventListener('change', listener);
      };
    }

    return () => {
      active = false;
    };
  }, [theme]);

  if (!windowReady) {
    return (
      <div className="app loading" style={{ height: '100vh', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
        <div className="spinner" />
      </div>
    );
  }

  const activeAccount = accounts.find(a => a.id === activeAccountId);

  // Switch account: update the store (sidebar highlight) AND tell the backend to
  // show that account's borderless CEF window.
  const handleSelectAccount = (id: string) => {
    setActiveAccount(id);
    invoke('set_active_account', { accountId: id }).catch((err) =>
      console.error('set_active_account failed:', err),
    );
  };

  return (
    <div className="app">
      <HeaderBar
        activeAccount={activeAccount}
        onSettingsClick={() => setShowSettings(true)}
        onAboutClick={() => setShowAbout(true)}
        onShortcutsClick={() => setShowKeyboardShortcuts(true)}
        onNewAccountClick={() => useStore.getState().setShowCreateAccount(true)}
      />
      
      <div className="app-content">
        <Sidebar
          width={sidebarWidth}
          onWidthChange={setSidebarWidth}
          accounts={accounts}
          activeAccountId={activeAccountId}
          onAccountClick={handleSelectAccount}
          onReorder={(ids) => invoke('reorder_accounts', { accountIds: ids })}
        />
        
        <div className="account-area" style={{ flex: 1, position: 'relative', minWidth: 0 }}>
          {activeAccount ? (
            <AccountView key={activeAccount.id} accountId={activeAccount.id} />
          ) : (
            <EmptyState onAddAccount={() => useStore.getState().setShowCreateAccount(true)} />
          )}
        </div>
      </div>

      <ToastContainer
        toasts={toasts}
        onDismiss={useStore.getState().removeToast}
        sidebarWidth={sidebarWidth}
      />

      {/* Window border resize handles for frameless CSD window */}
      <div
        style={{ position: 'fixed', right: 0, top: 0, bottom: 0, width: '4px', cursor: 'e-resize', zIndex: 99999 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'east' }); }}
      />
      <div
        style={{ position: 'fixed', bottom: 0, left: 0, right: 0, height: '4px', cursor: 's-resize', zIndex: 99999 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'south' }); }}
      />
      <div
        style={{ position: 'fixed', left: 0, top: 0, bottom: 0, width: '4px', cursor: 'w-resize', zIndex: 99999 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'west' }); }}
      />
      <div
        style={{ position: 'fixed', top: 0, left: 0, right: 0, height: '4px', cursor: 'n-resize', zIndex: 99999 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'north' }); }}
      />
      <div
        style={{ position: 'fixed', bottom: 0, right: 0, width: '12px', height: '12px', cursor: 'se-resize', zIndex: 100000 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'southeast' }); }}
      />
      <div
        style={{ position: 'fixed', bottom: 0, left: 0, width: '12px', height: '12px', cursor: 'sw-resize', zIndex: 100000 }}
        onMouseDown={(e) => { e.preventDefault(); invoke('window_start_resize_dragging', { direction: 'southwest' }); }}
      />
      
      <Modal isOpen={showCreateAccount} onClose={() => setShowCreateAccount(false)}>
        <CreateAccountDialog onClose={() => setShowCreateAccount(false)} />
      </Modal>

      <Modal isOpen={showSettings} onClose={() => setShowSettings(false)}>
        <SettingsDialog onClose={() => setShowSettings(false)} />
      </Modal>
      
      <Modal isOpen={showAbout} onClose={() => setShowAbout(false)}>
        <AboutDialog onClose={() => setShowAbout(false)} />
      </Modal>
      
      <Modal isOpen={showKeyboardShortcuts} onClose={() => setShowKeyboardShortcuts(false)}>
        <KeyboardShortcutsDialog onClose={() => setShowKeyboardShortcuts(false)} />
      </Modal>
      
      <Modal isOpen={showQuickSwitcher} onClose={() => setShowQuickSwitcher(false)}>
        <QuickSwitcher
          accounts={accounts}
          activeAccountId={activeAccountId}
          onSelect={handleSelectAccount}
          onClose={() => setShowQuickSwitcher(false)}
        />
      </Modal>
      
      <Modal isOpen={showSharePicker} onClose={() => setShowSharePicker(false)}>
        <SharePicker
          files={stagedFiles}
          accounts={accounts}
          onSelect={(accountId) => {
            invoke('complete_share', { accountId });
            setShowSharePicker(false);
          }}
          onClose={() => {
            invoke('clear_staged_files');
            setShowSharePicker(false);
          }}
        />
      </Modal>
    </div>
  );
}

function EmptyState({ onAddAccount }: { onAddAccount: () => void }) {
  return (
    <div className="empty-state" style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', height: '100%', padding: '2rem', textAlign: 'center' }}>
      <AppIcon size={112} style={{ marginBottom: '1.5rem', opacity: 0.85 }} />
      <h1 style={{ fontSize: '1.5rem', fontWeight: 600, marginBottom: '0.5rem' }}>No accounts yet</h1>
      <p style={{ color: 'var(--adwaita-text-secondary)', marginBottom: '1.5rem', maxWidth: '300px' }}>
        Add your first WhatsApp account to get started. Each account gets its own isolated session.
      </p>
      <button className="btn btn-primary" onClick={onAddAccount} style={{ padding: '0.75rem 1.5rem', fontSize: '1rem' }}>
        Add Account
      </button>
    </div>
  );
}

export default App;