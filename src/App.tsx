import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen, emit } from '@tauri-apps/api/event';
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
    stagedFiles,
    theme,
    setTheme,
    toasts,
    addToast,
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
          action: { label: 'Open', onClick: () => setActiveAccount(accountId) },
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

      const unlistenShare = await listen('share:staged', (event) => {
        const { files, targetAccount } = event.payload as { files: any[]; targetAccount?: string };
        setShowSharePicker(true);
      });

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
      };
    };

    setupTauri();
  }, []);

  useEffect(() => {
    // Apply theme
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  if (!windowReady) {
    return (
      <div className="app loading" style={{ height: '100vh', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
        <div className="spinner" />
      </div>
    );
  }

  const activeAccount = accounts.find(a => a.id === activeAccountId);

  return (
    <div className="app" data-theme={theme}>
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
          onAccountClick={setActiveAccount}
          onReorder={(ids) => invoke('reorder_accounts', { accountIds: ids })}
        />
        
        <div className="account-area" style={{ flex: 1, position: 'relative', minWidth: 0 }}>
          {activeAccount ? (
            <AccountView accountId={activeAccount.id} />
          ) : (
            <EmptyState onAddAccount={() => useStore.getState().setShowCreateAccount(true)} />
          )}
        </div>
      </div>

      <ToastContainer toasts={toasts} onDismiss={useStore.getState().removeToast} />
      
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
          onSelect={setActiveAccount}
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
      <svg className="empty-icon" width="128" height="128" viewBox="0 0 128 128" fill="none" xmlns="http://www.w3.org/2000/svg" style={{ marginBottom: '1.5rem', opacity: 0.6 }}>
        <circle cx="64" cy="64" r="56" stroke="currentColor" strokeWidth="2" strokeDasharray="8 4" />
        <path d="M32 72c0-13.255 10.745-24 24-24h16c8.837 0 16 7.163 16 16v8H32v-8z" fill="currentColor" />
        <path d="M80 56c0-8.837 7.163-16 16-16h16v24H96c-8.837 0-16-7.163-16-16z" fill="currentColor" />
      </svg>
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