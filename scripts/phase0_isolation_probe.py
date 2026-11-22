#!/usr/bin/env python3
"""Phase 0 probe: verify per-account session isolation with WebKitGTK 4.1.

Uses two persistent WebKit2.WebContext instances with distinct on-disk data
dirs (the mechanism the app will use per account), sets a cookie + localStorage
in account A on https://example.com, then checks account B cannot see it.
Prints JSON to stdout. No devel packages required.
"""
import json
import shutil
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import WebKit2, GLib  # noqa: E402

BASE = "/tmp/p0iso"
RESULTS = {"cookie_A": None, "cookie_B": None, "ls_B": None,
           "isolated_cookie": None, "isolated_localstorage": None, "errors": []}


def make_context(name):
    shutil.rmtree("%s/%s" % (BASE, name), ignore_errors=True)
    mgr = WebKit2.WebsiteDataManager(
        base_data_directory="%s/%s/data" % (BASE, name),
        base_cache_directory="%s/%s/cache" % (BASE, name),
    )
    return WebKit2.WebContext.new_with_website_data_manager(mgr)


def run_js(wv, js, cb):
    wv.run_javascript(js, None, cb, None)


def main():
    ctxA = make_context("A")
    ctxB = make_context("B")
    wvA = WebKit2.WebView.new_with_context(ctxA)
    wvB = WebKit2.WebView.new_with_context(ctxB)
    loop = GLib.MainLoop()
    state = {"stage": "A", "done": False}

    def on_b_done(_w, res, _u=None):
        try:
            val = wvB.run_javascript_finish(res)
            s = val.get_js_value().to_string() if val else "null"
            data = json.loads(s) if s and s != "null" else {}
            RESULTS["cookie_B"] = data.get("cookie")
            RESULTS["ls_B"] = data.get("ls")
            RESULTS["isolated_cookie"] = ("p0leak" not in (data.get("cookie") or ""))
            RESULTS["isolated_localstorage"] = data.get("ls") in (None, "", "null")
        except Exception as e:  # noqa: BLE001
            RESULTS["errors"].append("b_finish: %s" % e)
        loop.quit()

    def on_a_loaded(_w, event):
        if event != WebKit2.LoadEvent.FINISHED or state["done"]:
            return
        state["done"] = True
        RESULTS["cookie_A"] = "set"
        js = ("localStorage.setItem('p0','A');"
              "document.cookie='p0leak=A; path=/; SameSite=Lax';"
              "JSON.stringify({cookie:document.cookie, ls:localStorage.getItem('p0')})")
        run_js(wvA, js, on_a_js)

    def on_a_js(_w, res, _u=None):
        try:
            val = wvA.run_javascript_finish(res)
            s = val.get_js_value().to_string() if val else "null"
            data = json.loads(s) if s and s != "null" else {}
            RESULTS["cookie_A"] = data.get("cookie")
        except Exception as e:  # noqa: BLE001
            RESULTS["errors"].append("a_finish: %s" % e)
        # Now load the same origin in account B and read its (separate) storage.
        state["stage"] = "B"
        wvB.connect("load-changed", on_b_loaded)
        wvB.load_uri("https://example.com/")

    def on_b_loaded(_w, event):
        if event != WebKit2.LoadEvent.FINISHED or state["stage"] != "B":
            return
        state["stage"] = "done"
        run_js(wvB, "JSON.stringify({cookie:document.cookie, ls:localStorage.getItem('p0')})", on_b_done)

    wvA.connect("load-changed", on_a_loaded)
    wvA.load_uri("https://example.com/")

    def fallback():
        if not state["done"]:
            RESULTS["errors"].append("A load timed out")
            loop.quit()
        return False

    GLib.timeout_add(6000, fallback)
    GLib.timeout_add_seconds(25, loop.quit)
    loop.run()
    print(json.dumps(RESULTS, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())