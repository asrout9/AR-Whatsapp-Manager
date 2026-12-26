import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from '../../store';

const PRESET_COLORS = [
  '#25D366', // WhatsApp Green
  '#3584e4', // Adwaita Blue
  '#9141ac', // Adwaita Purple
  '#e66100', // Adwaita Orange
  '#e01b24', // Adwaita Red
  '#21a47a', // Adwaita Teal
  '#63452c', // Adwaita Brown
  '#77767b', // Adwaita Gray
];

const PRESET_EMOJIS = ['💼', '🏠', '📱', '💬', '✨', '👥', '🚀', '🎯'];

export function CreateAccountDialog({ onClose }: { onClose: () => void }) {
  const [name, setName] = useState('');
  const [color, setColor] = useState(PRESET_COLORS[0]);
  const [emoji, setEmoji] = useState(PRESET_EMOJIS[0]);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) {
      setError('Account name is required');
      return;
    }

    setIsSubmitting(true);
    setError(null);

    try {
      const created = await invoke<any>('create_account', {
        name: trimmed,
        color,
        emoji,
      });

      const accounts = await invoke<any[]>('list_accounts');
      useStore.getState().setAccounts(accounts);
      if (created?.id) {
        useStore.getState().setActiveAccount(created.id);
        invoke('set_active_account', { accountId: created.id }).catch(console.error);
      }

      useStore.getState().addToast({
        type: 'success',
        title: 'Account Created',
        message: `Account "${trimmed}" added successfully.`,
      });

      onClose();
    } catch (err: any) {
      setError(err?.message || String(err) || 'Failed to create account');
      setIsSubmitting(false);
    }
  };

  return (
    <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-4)' }}>
      <div>
        <h2 style={{
          fontSize: 'var(--adwaita-font-size-xl)',
          fontWeight: 'var(--adwaita-font-weight-bold)',
          color: 'var(--adwaita-text)',
          margin: 0,
          marginBottom: 'var(--adwaita-space-1)',
        }}>
          Add New Account
        </h2>
        <p style={{
          color: 'var(--adwaita-text-secondary)',
          fontSize: 'var(--adwaita-font-size-sm)',
          margin: 0,
        }}>
          Each account maintains an isolated WhatsApp Web session and profile.
        </p>
      </div>

      {error && (
        <div style={{
          padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
          backgroundColor: 'var(--adwaita-error-bg)',
          color: 'var(--adwaita-error-fg)',
          borderRadius: 'var(--adwaita-radius-md)',
          fontSize: 'var(--adwaita-font-size-sm)',
        }}>
          {error}
        </div>
      )}

      {/* Account Name */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
        <label style={{ fontSize: 'var(--adwaita-font-size-sm)', fontWeight: 'var(--adwaita-font-weight-medium)', color: 'var(--adwaita-text)' }}>
          Account Name
        </label>
        <input
          type="text"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="e.g. Work, Personal, Support"
          autoFocus
          style={{
            padding: 'var(--adwaita-space-2) var(--adwaita-space-3)',
            backgroundColor: 'var(--adwaita-bg-alt)',
            border: '1px solid var(--adwaita-border)',
            borderRadius: 'var(--adwaita-radius-md)',
            color: 'var(--adwaita-text)',
            fontSize: 'var(--adwaita-font-size-base)',
            outline: 'none',
          }}
        />
      </div>

      {/* Color Selection */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
        <label style={{ fontSize: 'var(--adwaita-font-size-sm)', fontWeight: 'var(--adwaita-font-weight-medium)', color: 'var(--adwaita-text)' }}>
          Badge Color
        </label>
        <div style={{ display: 'flex', gap: 'var(--adwaita-space-2)', flexWrap: 'wrap' }}>
          {PRESET_COLORS.map((c) => (
            <button
              key={c}
              type="button"
              onClick={() => setColor(c)}
              style={{
                width: '32px',
                height: '32px',
                borderRadius: '50%',
                backgroundColor: c,
                border: color === c ? '3px solid var(--adwaita-text)' : '2px solid transparent',
                cursor: 'pointer',
                transition: 'transform var(--adwaita-duration-fast)',
                transform: color === c ? 'scale(1.15)' : 'none',
                padding: 0,
              }}
              aria-label={c}
            />
          ))}
        </div>
      </div>

      {/* Emoji Selection */}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 'var(--adwaita-space-1)' }}>
        <label style={{ fontSize: 'var(--adwaita-font-size-sm)', fontWeight: 'var(--adwaita-font-weight-medium)', color: 'var(--adwaita-text)' }}>
          Icon / Emoji
        </label>
        <div style={{ display: 'flex', gap: 'var(--adwaita-space-2)', flexWrap: 'wrap' }}>
          {PRESET_EMOJIS.map((em) => (
            <button
              key={em}
              type="button"
              onClick={() => setEmoji(em)}
              style={{
                width: '36px',
                height: '36px',
                borderRadius: 'var(--adwaita-radius-md)',
                backgroundColor: emoji === em ? 'var(--adwaita-bg-hover)' : 'var(--adwaita-bg-alt)',
                border: emoji === em ? '2px solid var(--adwaita-accent-bg)' : '1px solid var(--adwaita-border)',
                cursor: 'pointer',
                fontSize: '1.25rem',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                padding: 0,
              }}
              aria-label={em}
            >
              {em}
            </button>
          ))}
        </div>
      </div>

      {/* Actions */}
      <div style={{
        display: 'flex',
        justifyContent: 'flex-end',
        gap: 'var(--adwaita-space-2)',
        marginTop: 'var(--adwaita-space-3)',
        paddingTop: 'var(--adwaita-space-3)',
        borderTop: '1px solid var(--adwaita-border)',
      }}>
        <button
          type="button"
          className="btn btn-flat"
          onClick={onClose}
          disabled={isSubmitting}
        >
          Cancel
        </button>
        <button
          type="submit"
          className="btn btn-primary"
          disabled={isSubmitting || !name.trim()}
        >
          {isSubmitting ? 'Creating...' : 'Add Account'}
        </button>
      </div>
    </form>
  );
}
