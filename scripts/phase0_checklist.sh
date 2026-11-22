#!/bin/bash
# Phase 0 Verification Checklist Script
# Run this on Fedora 44 / GNOME 50 Wayland to collect evidence

set -euo pipefail

OUTPUT_DIR="docs/phase0_evidence"
mkdir -p "$OUTPUT_DIR"

echo "=== Phase 0 Evidence Collection ==="
echo "Output directory: $OUTPUT_DIR"
echo ""

# 1. System info
echo "1. System Information"
{
    echo "## System Information"
    echo ""
    echo "### OS"
    cat /etc/os-release
    echo ""
    echo "### Kernel"
    uname -a
    echo ""
    echo "### GNOME Version"
    gnome-shell --version 2>/dev/null || echo "Not available"
    echo ""
    echo "### Wayland Display"
    echo "WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
    echo "XDG_SESSION_TYPE=$XDG_SESSION_TYPE"
    echo ""
    echo "### GPU"
    lspci -k | grep -A3 -i vga
    echo ""
    echo "### Mesa Version"
    glxinfo | grep "OpenGL version" 2>/dev/null || echo "glxinfo not available"
} > "$OUTPUT_DIR/01_system_info.txt" 2>&1

# 2. WebKitGTK version and build flags
echo "2. WebKitGTK Version and Build Info"
{
    echo "## WebKitGTK Information"
    echo ""
    echo "### pkg-config version"
    pkg-config --modversion webkit2gtk-4.1 2>/dev/null || echo "webkit2gtk-4.1 not found via pkg-config"
    echo ""
    echo "### RPM package info"
    rpm -qi webkit2gtk4.1 2>/dev/null || dnf info webkit2gtk4.1 2>/dev/null || echo "Not an RPM system or package not found"
    echo ""
    echo "### WebKitGTK build options (from webkit2gtk-4.0.pc or similar)"
    pkg-config --cflags webkit2gtk-4.1 2>/dev/null
    echo ""
    echo "### Check for WebRTC in WebKitGTK"
    # This requires compiling a small test or checking build logs
    echo "Note: WebRTC support requires WebKitGTK built with -DENABLE_WEB_RTC=ON"
    echo "Check Fedora build config: https://src.fedoraproject.org/rpms/webkit2gtk4.1"
} > "$OUTPUT_DIR/02_webkitgtk_info.txt" 2>&1

# 3. WebRTC API test via minimal browser
echo "3. Creating WebRTC Test Page"
cat > "$OUTPUT_DIR/webrtc_test.html" << 'EOF'
<!DOCTYPE html>
<html>
<head>
    <title>Phase 0 WebRTC Test</title>
    <style>
        body { font-family: system-ui; padding: 20px; max-width: 800px; margin: 0 auto; }
        .test { margin: 10px 0; padding: 10px; border: 1px solid #ccc; border-radius: 4px; }
        .pass { border-color: #4caf50; background: #e8f5e9; }
        .fail { border-color: #f44336; background: #fbe9e7; }
        button { padding: 8px 16px; margin: 5px; cursor: pointer; }
        pre { background: #f5f5f5; padding: 10px; overflow: auto; }
    </style>
</head>
<body>
    <h1>Phase 0 WebRTC Test</h1>
    <p>Open this in Epiphany (GNOME Web) or any WebKitGTK-based browser on Fedora 44</p>
    
    <div id="api-check" class="test">
        <h2>WebRTC API Availability</h2>
        <button onclick="checkAPIs()">Check APIs</button>
        <pre id="api-results">Click "Check APIs" to run</pre>
    </div>
    
    <div id="gum-test" class="test">
        <h2>getUserMedia Test (Microphone + Camera)</h2>
        <button onclick="testGetUserMedia()">Request Camera & Mic</button>
        <pre id="gum-results">Click button to test</pre>
        <video id="gum-video" autoplay muted style="max-width: 100%; display: none;"></video>
    </div>
    
    <div id="gdm-test" class="test">
        <h2>getDisplayMedia Test (Screen Share)</h2>
        <button onclick="testGetDisplayMedia()">Request Screen Share</button>
        <pre id="gdm-results">Click button to test</pre>
        <video id="gdm-video" autoplay style="max-width: 100%; display: none;"></video>
    </div>
    
    <div id="whatsapp-test" class="test">
        <h2>WhatsApp Web Load Test</h2>
        <button onclick="loadWhatsApp()">Load WhatsApp Web in Iframe</button>
        <pre id="wa-results">Click button to test</pre>
        <iframe id="wa-iframe" src="about:blank" style="width:100%;height:500px;border:1px solid #ccc;display:none;"></iframe>
    </div>

    <script>
        function setResult(id, passed, msg) {
            const el = document.getElementById(id);
            el.className = 'test ' + (passed ? 'pass' : 'fail');
            el.querySelector('pre').textContent = msg;
        }
        
        function checkAPIs() {
            const results = {
                RTCPeerConnection: typeof RTCPeerConnection !== 'undefined',
                RTCSessionDescription: typeof RTCSessionDescription !== 'undefined',
                RTCIceCandidate: typeof RTCIceCandidate !== 'undefined',
                MediaStream: typeof MediaStream !== 'undefined',
                getUserMedia: !!(navigator.mediaDevices && navigator.mediaDevices.getUserMedia),
                getDisplayMedia: !!(navigator.mediaDevices && navigator.mediaDevices.getDisplayMedia),
                userAgent: navigator.userAgent
            };
            document.getElementById('api-results').textContent = JSON.stringify(results, null, 2);
            const allPass = Object.values(results).slice(0, 6).every(v => v === true);
            setResult('api-check', allPass, JSON.stringify(results, null, 2));
        }
        
        let gumStream = null;
        async function testGetUserMedia() {
            const btn = event.target;
            btn.disabled = true;
            btn.textContent = 'Testing...';
            try {
                const stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: true });
                gumStream = stream;
                const video = document.getElementById('gum-video');
                video.srcObject = stream;
                video.style.display = 'block';
                document.getElementById('gum-results').textContent = 'SUCCESS: Got stream with ' + stream.getTracks().length + ' tracks';
                setResult('gum-test', true, 'getUserMedia works!');
            } catch (e) {
                document.getElementById('gum-results').textContent = 'FAILED: ' + e.message;
                setResult('gum-test', false, 'getUserMedia failed: ' + e.message);
            }
            btn.disabled = false;
            btn.textContent = 'Request Camera & Mic';
        }
        
        let gdmStream = null;
        async function testGetDisplayMedia() {
            const btn = event.target;
            btn.disabled = true;
            btn.textContent = 'Testing...';
            try {
                const stream = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: true });
                gdmStream = stream;
                const video = document.getElementById('gdm-video');
                video.srcObject = stream;
                video.style.display = 'block';
                document.getElementById('gdm-results').textContent = 'SUCCESS: Got display stream';
                setResult('gdm-test', true, 'getDisplayMedia works!');
                
                stream.getVideoTracks()[0].addEventListener('ended', () => {
                    document.getElementById('gdm-results').textContent += '\nStream ended (user stopped sharing)';
                });
            } catch (e) {
                document.getElementById('gdm-results').textContent = 'FAILED: ' + e.message;
                setResult('gdm-test', false, 'getDisplayMedia failed: ' + e.message);
            }
            btn.disabled = false;
            btn.textContent = 'Request Screen Share';
        }
        
        function loadWhatsApp() {
            const iframe = document.getElementById('wa-iframe');
            const btn = event.target;
            btn.disabled = true;
            btn.textContent = 'Loading...';
            iframe.style.display = 'block';
            iframe.src = 'https://web.whatsapp.com';
            
            let checked = false;
            const checkInterval = setInterval(() => {
                try {
                    const doc = iframe.contentDocument || iframe.contentWindow.document;
                    const title = doc.title;
                    const hasQR = !!doc.querySelector('canvas[aria-label*="QR" i], canvas[data-ref]');
                    const hasLinkText = doc.body.innerText.includes('Link with phone number') || 
                                       doc.body.innerText.includes('Link your phone');
                    
                    document.getElementById('wa-results').textContent = 
                        `Title: "${title}"\nQR Canvas: ${hasQR}\nLink Text: ${hasLinkText}`;
                    
                    if (hasQR || hasLinkText) {
                        clearInterval(checkInterval);
                        btn.disabled = false;
                        btn.textContent = 'Load WhatsApp Web';
                        setResult('whatsapp-test', true, 'WhatsApp Web loaded - QR/Link detected');
                    }
                } catch (e) {
                    // Cross-origin, try title only
                    try {
                        document.getElementById('wa-results').textContent = 'Title: ' + iframe.contentWindow.document.title;
                    } catch {}
                }
            }, 2000);
            
            // Timeout after 30 seconds
            setTimeout(() => {
                clearInterval(checkInterval);
                btn.disabled = false;
                btn.textContent = 'Load WhatsApp Web';
            }, 30000);
        }
    </script>
</body>
</html>
EOF

echo "Created $OUTPUT_DIR/webrtc_test.html"
echo "Open this in Epiphany (GNOME Web) to test WebRTC APIs"

# 4. Portal availability
echo "4. Checking Portal Availability"
{
    echo "## Portal Availability"
    echo ""
    echo "### xdg-desktop-portal"
    which xdg-desktop-portal && xdg-desktop-portal --version 2>/dev/null || echo "Not found"
    echo ""
    echo "### xdg-desktop-portal-gtk"
    which xdg-desktop-portal-gtk && xdg-desktop-portal-gtk --version 2>/dev/null || echo "Not found"
    echo ""
    echo "### PipeWire"
    which pipewire && pipewire --version 2>/dev/null || echo "Not found"
    echo ""
    echo "### Portal services running"
    systemctl --user status xdg-desktop-portal 2>/dev/null || echo "Not running"
    systemctl --user status xdg-desktop-portal-gtk 2>/dev/null || echo "Not running"
} > "$OUTPUT_DIR/04_portals.txt" 2>&1

# 5. Tauri version check
echo "5. Tauri Version Check"
{
    echo "## Tauri Version Check"
    echo ""
    echo "### Tauri CLI"
    cargo tauri --version 2>/dev/null || echo "Tauri CLI not installed"
    echo ""
    echo "### Rust version"
    rustc --version
    echo ""
    echo "### Cargo version"
    cargo --version
} > "$OUTPUT_DIR/05_tauri_version.txt" 2>&1

echo ""
echo "=== Phase 0 Checklist ==="
echo "Manual steps required:"
echo "1. Open $OUTPUT_DIR/webrtc_test.html in Epiphany (GNOME Web)"
echo "2. Run each test button and record results"
echo "3. Check if WhatsApp Web loads and shows QR code"
echo "4. Verify session persists after closing/reopening browser"
echo "5. Fill in docs/PHASE0_VERDICT.md with results"
echo ""
echo "Evidence collected in: $OUTPUT_DIR/"
ls -la "$OUTPUT_DIR/"