# Injected Scripts Documentation

All scripts injected into account webviews are static, reviewed, and listed here. They run in the isolated WhatsApp Web context and must not exfiltrate any data.

## Scripts

### 1. Navigation Allowlist Enforcement (`navigation-blocker.js`)

**Purpose**: Block navigation to non-WhatsApp domains, open external links in system browser.

**Injection Point**: Before page load (initialization script)

```javascript
(function() {
  'use strict';
  
  const ALLOWED_ORIGINS = [
    'https://web.whatsapp.com',
    'https://*.whatsapp.net',
    'https://*.whatsapp.com',
    'https://mmg.whatsapp.net',
    'https://pps.whatsapp.net',
  ];
  
  function isAllowed(url) {
    try {
      const u = new URL(url);
      return ALLOWED_ORIGINS.some(pattern => {
        if (pattern.startsWith('*.')) {
          const domain = pattern.slice(2);
          return u.hostname === domain || u.hostname.endsWith('.' + domain);
        }
        return u.origin === pattern;
      });
    } catch {
      return false;
    }
  }
  
  // Intercept link clicks
  document.addEventListener('click', (e) => {
    const link = e.target.closest('a[href]');
    if (link && !isAllowed(link.href)) {
      e.preventDefault();
      // Signal to host to open in system browser
      window.postMessage({ type: 'ARWM_OPEN_EXTERNAL', url: link.href }, '*');
    }
  }, true);
  
  // Intercept navigation
  const originalPushState = history.pushState;
  history.pushState = function(...args) {
    if (args[2] && !isAllowed(args[2])) {
      window.postMessage({ type: 'ARWM_OPEN_EXTERNAL', url: args[2] }, '*');
      return;
    }
    return originalPushState.apply(this, args);
  };
  
  const originalReplaceState = history.replaceState;
  history.replaceState = function(...args) {
    if (args[2] && !isAllowed(args[2])) {
      window.postMessage({ type: 'ARWM_OPEN_EXTERNAL', url: args[2] }, '*');
      return;
    }
    return originalReplaceState.apply(this, args);
  };
  
  window.addEventListener('popstate', () => {
    if (!isAllowed(location.href)) {
      window.postMessage({ type: 'ARWM_OPEN_EXTERNAL', url: location.href }, '*');
    }
  });
})();
```

**Data Read**: Current URL, clicked link href
**Data Sent**: `postMessage` to host with external URL (no personal data)

---

### 2. Title Observer (`title-observer.js`)

**Purpose**: Extract unread count and session state from page title.

**Injection Point**: After DOM ready

```javascript
(function() {
  'use strict';
  
  function parseTitle(title) {
    // Format: "(N) WhatsApp" or "WhatsApp"
    const unreadMatch = title.match(/\((\d+)\)\s*WhatsApp/);
    const unread = unreadMatch ? parseInt(unreadMatch[1], 10) : 0;
    
    const lower = title.toLowerCase();
    let sessionState = 'Unknown';
    if (lower.includes('whatsapp')) {
      if (lower.includes('qr') || lower.includes('link') || lower.includes('scan')) {
        sessionState = 'NeedsLogin';
      } else if (lower.includes('offline') || lower.includes('no internet')) {
        sessionState = 'Offline';
      } else if (lower.includes('logged out') || lower.includes('session expired')) {
        sessionState = 'LoggedOut';
      } else {
        sessionState = 'Connected';
      }
    }
    
    return { title, unread, sessionState };
  }
  
  // Initial
  window.postMessage({ type: 'ARWM_TITLE_CHANGED', ...parseTitle(document.title) }, '*');
  
  // Observe changes
  const observer = new MutationObserver(() => {
    window.postMessage({ type: 'ARWM_TITLE_CHANGED', ...parseTitle(document.title) }, '*');
  });
  
  observer.observe(document.querySelector('title'), { childList: true });
  
  // Also watch for SPA title changes
  const originalTitle = Object.getOwnPropertyDescriptor(Document.prototype, 'title');
  if (originalTitle && originalTitle.set) {
    Object.defineProperty(document, 'title', {
      set(value) {
        originalTitle.set.call(this, value);
        window.postMessage({ type: 'ARWM_TITLE_CHANGED', ...parseTitle(value) }, '*');
      },
      get() { return originalTitle.get.call(this); },
      configurable: true,
    });
  }
})();
```

**Data Read**: `document.title`
**Data Sent**: `postMessage` with title, unread count (number), session state (enum)

---

### 3. Notification Interceptor (`notification-interceptor.js`)

**Purpose**: Capture WhatsApp Web's Notification API calls and forward to host for native desktop notifications.

**Injection Point**: Before page load (initialization script)

```javascript
(function() {
  'use strict';
  
  if (!window.Notification) return;
  
  const OriginalNotification = window.Notification;
  
  window.Notification = function(title, options) {
    const notification = new OriginalNotification(title, options);
    
    // Forward to host
    window.postMessage({
      type: 'ARWM_WEB_NOTIFICATION',
      title: title,
      body: options?.body || '',
      icon: options?.icon || '',
      tag: options?.tag || '',
      requireInteraction: options?.requireInteraction || false,
    }, '*');
    
    return notification;
  };
  
  window.Notification.prototype = OriginalNotification.prototype;
  window.Notification.permission = OriginalNotification.permission;
  window.Notification.requestPermission = OriginalNotification.requestPermission.bind(OriginalNotification);
  
  // Also catch service worker notifications
  if (navigator.serviceWorker) {
    navigator.serviceWorker.addEventListener('message', (event) => {
      if (event.data?.type === 'notification') {
        window.postMessage({
          type: 'ARWM_WEB_NOTIFICATION',
          title: event.data.title,
          body: event.data.body || '',
          icon: event.data.icon || '',
          tag: event.data.tag || '',
          requireInteraction: event.data.requireInteraction || false,
        }, '*');
      }
    });
  }
})();
```

**Data Read**: Notification title, body, icon, tag, requireInteraction
**Data Sent**: `postMessage` to host (host shows native notification via `notify-rust`)

---

### 4. File Chooser Response Handler (`file-chooser-handler.js`)

**Purpose**: Allow host to inject files into WhatsApp Web's file input when user clicks attach.

**Injection Point**: After DOM ready

```javascript
(function() {
  'use strict';
  
  // Listen for host-staged files
  window.addEventListener('message', (event) => {
    if (event.data?.type === 'ARWM_FILE_CHOOSER_RESPONSE') {
      const { files, inputSelector } = event.data;
      
      // Find the file input (WhatsApp Web uses hidden inputs)
      const input = document.querySelector(inputSelector || 'input[type="file"]');
      if (input && files?.length) {
        // Create DataTransfer with staged files
        const dt = new DataTransfer();
        files.forEach(file => {
          // file is { name, type, path } - we need to create File objects
          // Note: Cannot create File from path in sandboxed context
          // Host uses engine's file-chooser API instead (WebKitGTK run-file-chooser / CEF file-dialog)
        });
        input.files = dt.files;
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
    }
  });
  
  // Signal readiness
  window.postMessage({ type: 'ARWM_FILE_CHOOSER_READY' }, '*');
})();
```

**Note**: Actual file injection is done via engine's native file-chooser API (WebKitGTK `run-file-chooser` signal / CEF `OnFileDialog` callback), not via JS. This script only signals readiness.

**Data Read**: None
**Data Sent**: `ARWM_FILE_CHOOSER_READY` signal

---

### 5. Call State Detector (`call-detector.js`)

**Purpose**: Detect incoming/ongoing calls to prevent hibernation and show indicators.

**Injection Point**: After DOM ready

```javascript
(function() {
  'use strict';
  
  let inCall = false;
  
  function checkCallState() {
    // WhatsApp Web adds specific classes/attributes during calls
    const callElements = document.querySelectorAll('[data-testid="call-panel"], .call-container, [aria-label*="call" i]');
    const hasCallUI = callElements.length > 0;
    
    // Also check for WebRTC tracks
    let hasTracks = false;
    if (window.peerConnections) {
      hasTracks = Array.from(window.peerConnections.values()).some(pc => 
        pc.getSenders().some(s => s.track && s.track.enabled)
      );
    }
    
    const newInCall = hasCallUI || hasTracks;
    
    if (newInCall !== inCall) {
      inCall = newInCall;
      window.postMessage({ type: 'ARWM_CALL_STATE', inCall }, '*');
    }
  }
  
  // Poll every 2 seconds (low overhead)
  setInterval(checkCallState, 2000);
  
  // Also listen for call-related events
  document.addEventListener('click', (e) => {
    if (e.target.closest('[data-testid="call-button"], [data-testid="video-call-button"]')) {
      // Outgoing call initiated
      setTimeout(() => window.postMessage({ type: 'ARWM_CALL_STATE', inCall: true }, '*'), 1000);
    }
  });
})();
```

**Data Read**: DOM elements for call UI, WebRTC peer connections (if exposed)
**Data Sent**: `postMessage` with `inCall` boolean

---

### 6. Zoom CSS Injector (`zoom-injector.js`)

**Purpose**: Apply per-account font scaling (non-invasive, avoids layout breakage).

**Injection Point**: After DOM ready, on zoom change

```javascript
(function() {
  'use strict';
  
  function applyFontScaling(scale) {
    if (scale === 1) {
      document.documentElement.style.removeProperty('--arwm-font-scale');
      return;
    }
    document.documentElement.style.setProperty('--arwm-font-scale', scale);
  }
  
  // WhatsApp Web uses rem units; we inject a CSS variable
  const style = document.createElement('style');
  style.textContent = `
    :root { --arwm-font-scale: 1; }
    * { font-size: calc(1rem * var(--arwm-font-scale)) !important; }
    /* Exempt icons and fixed-size elements */
    [data-icon], .emoji, [role="img"] { font-size: inherit !important; }
  `;
  document.head.appendChild(style);
  
  window.addEventListener('message', (event) => {
    if (event.data?.type === 'ARWM_SET_FONT_SCALE') {
      applyFontScaling(event.data.scale);
    }
  });
})();
```

**Data Read**: None
**Data Sent**: None (receives `ARWM_SET_FONT_SCALE` from host)

---

## Verification Checklist

Each script must pass:

- [ ] No `fetch`, `XMLHttpRequest`, `navigator.sendBeacon`, or network calls
- [ ] No access to `localStorage`, `IndexedDB`, `cookies` beyond WhatsApp's own
- [ ] No `eval`, `Function`, `setTimeout` with string arguments
- [ ] Only communicates via `window.postMessage` to host origin
- [ ] Listed in this document with purpose, injection point, data read/sent
- [ ] Reviewed by at least one other contributor before merge

## Testing

Run in CI with fake WhatsApp Web page (`tests/fixtures/fake-whatsapp-web/`) that:
- Simulates title changes
- Fires Notification API
- Has file inputs
- Has call-like elements
- Verifies `postMessage` output matches expected schema