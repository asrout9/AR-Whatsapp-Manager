#!/usr/bin/env python3
"""Phase 0 probe: verify WebKitGTK WebRTC / media APIs on the real host.

Runs a real WebKitGTK (4.1, the same GTK3+libsoup3 stack wry/Tauri 2 use on
Linux) WebView, toggles the enable-webrtc / enable-media-stream settings, and
reports which browser media APIs are actually present. Prints JSON to stdout.

No devel packages required: uses GObject-introspection typelibs installed on
the host. The view is never realized (no GL needed); JS/DOM only.

Usage:
  phase0_webrtc_probe.py         # API surface + getUserMedia(0 tracks) probe
  phase0_webrtc_probe.py wa      # also load web.whatsapp.com and report QR state
"""
import json
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")

from gi.repository import Gtk, WebKit2, GLib  # noqa: E402

WA_MODE = len(sys.argv) > 1 and sys.argv[1] == "wa"

RESULTS = {
    "webkitgtk_api": "4.1 (GTK3 + libsoup3, matches wry/Tauri2 Linux)",
    "webkit_version": None,
    "settings_default_enable_webrtc": None,
    "settings_default_enable_media_stream": None,
    "js": {},
    "wa_load": {},
    "errors": [],
}

JS_API = r"""
(function () {
  const md = navigator.mediaDevices || {};
  return JSON.stringify({
    RTCPeerConnection: typeof RTCPeerConnection,
    RTCSessionDescription: typeof RTCSessionDescription,
    RTCIceCandidate: typeof RTCIceCandidate,
    MediaStream: typeof MediaStream,
    getUserMedia: typeof md.getUserMedia,
    getDisplayMedia: typeof md.getDisplayMedia,
    enumerateDevices: typeof md.enumerateDevices,
    userAgent: navigator.userAgent
  });
})();
"""

JS_GUM = r"""
(async function () {
  const out = {};
  try {
    const s = await navigator.mediaDevices.getUserMedia({ audio: false, video: false });
    out.getUserMedia = 'resolved:' + s.getTracks().length + ' tracks';
    s.getTracks().forEach(t => t.stop());
  } catch (e) { out.getUserMedia = 'rejected:' + e.name + ':' + e.message; }
  return JSON.stringify(out);
})();
"""

JS_WA = r"""
(function () {
  const bodyText = (document.body && document.body.innerText) || "";
  return JSON.stringify({
    title: document.title,
    url: location.href,
    hasQRCanvas: !!document.querySelector('canvas[aria-label*="scan" i], canvas[data-ref]'),
    hasLinkPhone: /link with phone number/i.test(bodyText),
    bodySample: bodyText.slice(0, 200)
  });
})();
"""


def main():
    try:
        RESULTS["webkit_version"] = "%d.%d.%d" % (
            WebKit2.get_major_version(),
            WebKit2.get_minor_version(),
            WebKit2.get_micro_version(),
        )
    except Exception as e:  # noqa: BLE001
        RESULTS["errors"].append("version: %s" % e)

    ctx = WebKit2.WebContext.new_ephemeral()
    webview = WebKit2.WebView.new_with_context(ctx)

    settings = webview.get_settings()
    RESULTS["settings_default_enable_webrtc"] = bool(settings.get_enable_webrtc())
    RESULTS["settings_default_enable_media_stream"] = bool(
        settings.get_enable_media_stream()
    )
    # Toggle the runtime settings that wry does NOT set by default.
    settings.set_enable_webrtc(True)
    settings.set_enable_media_stream(True)
    try:
        settings.set_enable_encrypted_media(True)
    except Exception:  # noqa: BLE001
        pass

    def on_permission_request(_wv, request):
        ptype = request.get_permission()
        allowed = (
            WebKit2.PermissionType.MEDIA_AUDIO_CAPTURE,
            WebKit2.PermissionType.MEDIA_VIDEO_CAPTURE,
            WebKit2.PermissionType.MEDIA_AUDIO_VIDEO_CAPTURE,
        )
        request.allow() if ptype in allowed else request.deny()
        return True

    webview.connect("permission-request", on_permission_request)

    loop = GLib.MainLoop()
    state = {"stage": "boot"}

    def finish(stage):
        state["stage"] = stage
        loop.quit()
        return False

    def eval_js(js, on_done):
        webview.run_javascript(js, None, on_done, None)

    def on_api_done(_wv, res, _ud=None):
        try:
            val = webview.run_javascript_finish(res)
            s = val.get_js_value().to_string() if val else "null"
            RESULTS["js"] = json.loads(s) if s and s != "null" else {"raw": s}
        except Exception as e:  # noqa: BLE001
            RESULTS["errors"].append("api_finish: %s" % e)
        if WA_MODE:
            eval_js(JS_WA, on_wa_done)
        else:
            GLib.timeout_add(150, on_gum_done_and_finish, webview)

    def on_gum_done_and_finish(webview):
        eval_js(JS_GUM, on_gum_done)

    def on_gum_done(_wv, res, _ud=None):
        try:
            val = webview.run_javascript_finish(res)
            s = val.get_js_value().to_string() if val else "null"
            RESULTS["js"]["gum_probe"] = json.loads(s) if s and s != "null" else s
        except Exception as e:  # noqa: BLE001
            RESULTS["errors"].append("gum_finish: %s" % e)
        GLib.timeout_add(100, lambda: finish("done"))

    def on_wa_done(_wv, res, _ud=None):
        try:
            val = webview.run_javascript_finish(res)
            s = val.get_js_value().to_string() if val else "null"
            RESULTS["wa_load"] = json.loads(s) if s and s != "null" else {"raw": s}
        except Exception as e:  # noqa: BLE001
            RESULTS["errors"].append("wa_finish: %s" % e)
        GLib.timeout_add(300, lambda: finish("done"))

    def on_load_changed(_wv, event):
        if event != WebKit2.LoadEvent.FINISHED:
            return
        if state["stage"] == "boot":
            state["stage"] = "evaluating"
            # Always probe the API surface first (secure-context gating differs
            # between about:blank and the real https origin), then branch.
            eval_js(JS_API, on_api_done)

    webview.connect("load-changed", on_load_changed)
    webview.load_uri("https://web.whatsapp.com/" if WA_MODE else "about:blank")
    # Fallback if load-changed never fires on an unrealized view.
    def fallback():
        if state["stage"] == "boot":
            state["stage"] = "evaluating"
            eval_js(JS_API, on_api_done)
        return False

    GLib.timeout_add(3000 if not WA_MODE else 12000, fallback)
    GLib.timeout_add_seconds(30, lambda: finish("hard-timeout"))
    loop.run()
    print(json.dumps(RESULTS, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())