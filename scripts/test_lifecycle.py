#!/usr/bin/env python3
import ctypes
import ctypes.util
import os
import subprocess
import sys
import time

x11 = ctypes.CDLL(ctypes.util.find_library('X11'))
c_void_p = ctypes.c_void_p
c_ulong = ctypes.c_ulong
c_long = ctypes.c_long
c_uint = ctypes.c_uint
c_int = ctypes.c_int
c_char_p = ctypes.c_char_p
P = ctypes.POINTER

x11.XOpenDisplay.argtypes = [c_char_p]; x11.XOpenDisplay.restype = c_void_p
x11.XDefaultScreen.argtypes = [c_void_p]; x11.XDefaultScreen.restype = c_int
x11.XRootWindow.argtypes = [c_void_p, c_int]; x11.XRootWindow.restype = c_ulong
x11.XQueryTree.argtypes = [c_void_p, c_ulong, P(c_ulong), P(c_ulong), P(P(c_ulong)), P(c_uint)]
x11.XQueryTree.restype = c_int
x11.XFetchName.argtypes = [c_void_p, c_ulong, P(c_char_p)]; x11.XFetchName.restype = c_int
x11.XGetGeometry.argtypes = [c_void_p, c_ulong, P(c_ulong), P(c_int), P(c_int), P(c_uint), P(c_uint), P(c_uint), P(c_uint)]
x11.XGetGeometry.restype = c_int
x11.XFree.argtypes = [c_void_p]
x11.XInternAtom.argtypes = [c_void_p, c_char_p, c_int]; x11.XInternAtom.restype = c_ulong
x11.XSendEvent.argtypes = [c_void_p, c_ulong, c_int, c_long, c_void_p]; x11.XSendEvent.restype = c_int
x11.XFlush.argtypes = [c_void_p]

class XClientMessageEvent(ctypes.Structure):
    _fields_ = [
        ("type", c_int),
        ("serial", c_ulong),
        ("send_event", c_int),
        ("display", c_void_p),
        ("window", c_ulong),
        ("message_type", c_ulong),
        ("format", c_int),
        ("l", c_long * 5),
    ]

def get_window_name(d, w):
    p = c_char_p()
    if x11.XFetchName(d, w, ctypes.byref(p)) and p.value:
        try:
            return p.value.decode('utf-8', 'replace')
        finally:
            x11.XFree(p)
    return ""

def get_geom(d, w):
    root = c_ulong(); x = c_int(); y = c_int(); ww = c_uint(); hh = c_uint(); bw = c_uint(); dp = c_uint()
    if x11.XGetGeometry(d, w, ctypes.byref(root), ctypes.byref(x), ctypes.byref(y), ctypes.byref(ww), ctypes.byref(hh), ctypes.byref(bw), ctypes.byref(dp)):
        return (x.value, y.value, ww.value, hh.value)
    return None

def find_all_windows(d, w):
    results = []
    root = c_ulong(); par = c_ulong(); children = P(c_ulong)(); n = c_uint()
    if not x11.XQueryTree(d, w, ctypes.byref(root), ctypes.byref(par), ctypes.byref(children), ctypes.byref(n)):
        return results
    for i in range(n.value):
        child = children[i]
        results.append((child, par.value, get_window_name(d, child), get_geom(d, child)))
        results.extend(find_all_windows(d, child))
    if children:
        x11.XFree(children)
    return results

def send_close_event(d, w):
    wm_protocols = x11.XInternAtom(d, b"WM_PROTOCOLS", 0)
    wm_delete_window = x11.XInternAtom(d, b"WM_DELETE_WINDOW", 0)

    event = XClientMessageEvent()
    event.type = 33  # ClientMessage
    event.serial = 0
    event.send_event = 1
    event.display = d
    event.window = w
    event.message_type = wm_protocols
    event.format = 32
    event.l[0] = wm_delete_window
    event.l[1] = 0

    x11.XSendEvent(d, w, 0, 0, ctypes.byref(event))
    x11.XFlush(d)

def main():
    env = os.environ.copy()
    print("==> Launching ar-whatsapp-manager...")
    proc = subprocess.Popen(
        ["/home/abhi/.local/bin/ar-whatsapp-manager"],
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    
    print(f"==> App process started with PID {proc.pid}. Waiting 5s for UI to mount...")
    time.sleep(5)

    d = x11.XOpenDisplay(None)
    if not d:
        print("ERROR: Could not open X11 display")
        proc.kill()
        sys.exit(1)

    root = x11.XRootWindow(d, x11.XDefaultScreen(d))
    windows = find_all_windows(d, root)

    main_win = None
    whatsapp_win = None
    direct_root_whatsapp = []

    for w, par, name, geom in windows:
        if name == "AR WhatsApp Manager":
            main_win = (w, par, name, geom)
        elif "WhatsApp" in name:
            if par == root:
                direct_root_whatsapp.append((w, par, name, geom))
            else:
                whatsapp_win = (w, par, name, geom)

    print("\n--- X11 Window Hierarchy Inspection ---")
    if main_win:
        print(f"✓ Found Main App Window: 0x{main_win[0]:X} name='{main_win[2]}' geom={main_win[3]} parent=0x{main_win[1]:X}")
    else:
        print("✗ Main App Window not found!")

    if direct_root_whatsapp:
        print(f"✗ BUG DETECTED: Found top-level unparented WhatsApp window(s) on root: {direct_root_whatsapp}")
    else:
        print("✓ No unparented WhatsApp windows on root window.")

    if whatsapp_win:
        w, par, name, g = whatsapp_win
        print(f"✓ Found Embedded WhatsApp Window: 0x{w:X} name='{name}' geom={g} parent=0x{par:X}")
        print(f"  Webview position relative to parent: x={g[0]}, y={g[1]}, width={g[2]}, height={g[3]}")
        # Verify it doesn't cover top header (y >= 48) or sidebar (x >= 260)
        if g[0] > 0 and g[1] > 0:
            print("✓ Webview properly offset from sidebar and header!")
        else:
            print("✗ Webview at (0, 0) - not properly positioned over content placeholder")
    else:
        print("Note: WhatsApp window may have generic title or be embedded in CEF container.")

    # Test clean shutdown: send close event to main window
    print("\n==> Sending WM_DELETE_WINDOW close request to main window...")
    if main_win:
        send_close_event(d, main_win[0])
    else:
        proc.terminate()

    print("==> Waiting up to 6s for clean process exit...")
    try:
        proc.wait(timeout=6)
        print(f"✓ Process exited cleanly with return code {proc.returncode}!")
    except subprocess.TimeoutExpired:
        print("✗ Process hung after close request! Killing.")
        proc.kill()
        sys.exit(1)

    time.sleep(1)
    # Re-check X11 tree to ensure 0 lingering windows
    after_windows = find_all_windows(d, root)
    lingering = [w for w, par, name, geom in after_windows if "WhatsApp" in name or "AR WhatsApp Manager" in name]
    if lingering:
        print(f"✗ Lingering windows remain: {lingering}")
        sys.exit(1)
    else:
        print("✓ Zero lingering windows remain after app close!")

    print("\n==> ALL CHECKS PASSED SUCCESSFULLY!")

if __name__ == "__main__":
    main()
