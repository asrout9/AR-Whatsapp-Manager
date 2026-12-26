import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';

export interface Account {
  id: string;
  name: string;
  color: string;
  emoji?: string;
  avatarPath?: string;
  order: number;
  isPinned: boolean;
  isMuted: boolean;
  zoom: number;
  hibernationEnabled: boolean;
  hibernationTimeoutMinutes: number;
  proxy?: string;
  createdAt: string;
  updatedAt: string;
  lastActiveAt?: string;
  sessionState: 'Unknown' | 'Connected' | 'NeedsLogin' | 'LoggedOut' | 'Offline' | 'InCall';
  unreadCount: number;
  isInCall: boolean;
}

export interface Toast {
  id: string;
  type: 'info' | 'success' | 'warning' | 'error';
  title: string;
  message?: string;
  action?: { label: string; onClick: () => void };
  duration?: number;
}

export interface SharedFile {
  path: string;
  mimeType: string;
  name: string;
  size: number;
  thumbnail?: string;
}

export interface Settings {
  appearance: { theme: 'System' | 'Light' | 'Dark'; [key: string]: unknown };
  content: { [key: string]: unknown };
  notifications: { [key: string]: unknown };
  privacy: { [key: string]: unknown };
  behavior: { [key: string]: unknown };
  performance: { [key: string]: unknown };
  advanced: { [key: string]: unknown };
}

const defaultSettings: Settings = {
  appearance: { theme: 'System' },
  content: {},
  notifications: {},
  privacy: {},
  behavior: {},
  performance: {},
  advanced: {},
};

interface StoreState {
  // Accounts
  accounts: Account[];
  activeAccountId: string | null;
  setAccounts: (accounts: Account[]) => void;
  addAccount: (account: Account) => void;
  updateAccount: (id: string, updates: Partial<Account>) => void;
  removeAccount: (id: string) => void;
  reorderAccounts: (ids: string[]) => void;
  setActiveAccount: (id: string) => void;
  updateAccountFromTitle: (accountId: string, title: string) => void;
  
  // UI
  sidebarWidth: number;
  setSidebarWidth: (width: number) => void;
  theme: 'light' | 'dark' | 'system';
  setTheme: (theme: 'light' | 'dark' | 'system') => void;
  
  // Modals
  showSettings: boolean;
  setShowSettings: (show: boolean) => void;
  showAbout: boolean;
  setShowAbout: (show: boolean) => void;
  showKeyboardShortcuts: boolean;
  setShowKeyboardShortcuts: (show: boolean) => void;
  showQuickSwitcher: boolean;
  setShowQuickSwitcher: (show: boolean) => void;
  showSharePicker: boolean;
  setShowSharePicker: (show: boolean) => void;
  showCreateAccount: boolean;
  setShowCreateAccount: (show: boolean) => void;
  
  // Share
  stagedFiles: SharedFile[];
  setStagedFiles: (files: SharedFile[]) => void;
  addStagedFile: (file: SharedFile) => void;
  clearStagedFiles: () => void;
  
  // Toasts
  toasts: Toast[];
  addToast: (toast: Omit<Toast, 'id'>) => void;
  removeToast: (id: string) => void;

  // Settings
  settings: Settings;
  setSettings: (settings: Settings) => void;
}

const parseUnreadFromTitle = (title: string): number => {
  const match = title.match(/\((\d+)\)\s*WhatsApp/);
  return match ? parseInt(match[1], 10) : 0;
};

const detectSessionState = (title: string): Account['sessionState'] => {
  const lower = title.toLowerCase();
  if (lower.includes('whatsapp')) {
    if (lower.includes('qr') || lower.includes('link') || lower.includes('scan')) return 'NeedsLogin';
    if (lower.includes('offline') || lower.includes('no internet')) return 'Offline';
    if (lower.includes('logged out') || lower.includes('session expired')) return 'LoggedOut';
    return 'Connected';
  }
  return 'Unknown';
};

export const useStore = create<StoreState>()(
  persist(
    (set) => ({
      // Accounts
      accounts: [],
      activeAccountId: null,
      setAccounts: (accounts) => set({ accounts }),
      addAccount: (account) => set((state) => ({ accounts: [...state.accounts, account] })),
      updateAccount: (id, updates) => set((state) => ({
        accounts: state.accounts.map((a) => (a.id === id ? { ...a, ...updates } : a)),
      })),
      removeAccount: (id) => set((state) => ({
        accounts: state.accounts.filter((a) => a.id !== id),
        activeAccountId: state.activeAccountId === id ? null : state.activeAccountId,
      })),
      reorderAccounts: (ids) => set((state) => ({
        accounts: state.accounts
          .map((a) => ({ ...a, order: ids.indexOf(a.id) }))
          .sort((a, b) => a.order - b.order),
      })),
      setActiveAccount: (id) => set({ activeAccountId: id }),
      updateAccountFromTitle: (accountId, title) => set((state) => ({
        accounts: state.accounts.map((a) =>
          a.id === accountId
            ? {
                ...a,
                unreadCount: parseUnreadFromTitle(title),
                sessionState: detectSessionState(title),
              }
            : a
        ),
      })),

      // UI
      sidebarWidth: 260,
      setSidebarWidth: (width) => set({ sidebarWidth: Math.max(64, Math.min(420, width)) }),
      theme: 'system',
      setTheme: (theme) => set({ theme }),

      // Modals
      showSettings: false,
      setShowSettings: (show) => set({ showSettings: show }),
      showAbout: false,
      setShowAbout: (show) => set({ showAbout: show }),
      showKeyboardShortcuts: false,
      setShowKeyboardShortcuts: (show) => set({ showKeyboardShortcuts: show }),
      showQuickSwitcher: false,
      setShowQuickSwitcher: (show) => set({ showQuickSwitcher: show }),
      showSharePicker: false,
      setShowSharePicker: (show) => set({ showSharePicker: show }),
      showCreateAccount: false,
      setShowCreateAccount: (show) => set({ showCreateAccount: show }),

      // Share
      stagedFiles: [],
      setStagedFiles: (files) => set({ stagedFiles: files }),
      addStagedFile: (file) => set((state) => ({ stagedFiles: [...state.stagedFiles, file] })),
      clearStagedFiles: () => set({ stagedFiles: [] }),

      // Toasts
      toasts: [],
      addToast: (toast) =>
        set((state) => ({
          toasts: [
            ...state.toasts,
            { ...toast, id: crypto.randomUUID() },
          ],
        })),
      removeToast: (id) => set((state) => ({ toasts: state.toasts.filter((t) => t.id !== id) })),

      // Settings
      settings: defaultSettings,
      setSettings: (settings) => set({ settings }),
    }),
    {
      name: 'ar-whatsapp-manager-store',
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        sidebarWidth: state.sidebarWidth,
        theme: state.theme,
      }),
    }
  )
);