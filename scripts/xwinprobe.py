import ctypes, ctypes.util, sys, os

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
x11.XGetWindowAttributes.argtypes = [c_void_p, c_ulong, c_void_p]; x11.XGetWindowAttributes.restype = c_int
x11.XFree.argtypes = [c_void_p]

class XClassHint(ctypes.Structure):
    _fields_ = [("res_name", c_char_p), ("res_class", c_char_p)]

x11.XGetClassHint.argtypes = [c_void_p, c_ulong, P(XClassHint)]
x11.XGetClassHint.restype = c_int

class XWindowAttributes(ctypes.Structure):
    _fields_ = [("x", c_int), ("y", c_int), ("width", c_int), ("height", c_int),
                ("border_width", c_int), ("depth", c_int), ("visual", c_void_p),
                ("root", c_ulong), ("class_", c_int), ("bit_gravity", c_int),
                ("win_gravity", c_int), ("backing_store", c_int),
                ("backing_planes", c_ulong), ("backing_pixel", c_ulong),
                ("save_under", c_int), ("colormap", c_ulong),
                ("map_installed", c_int), ("map_state", c_int),
                ("all_event_masks", c_long), ("your_event_mask", c_long),
                ("do_not_propagate_mask", c_long), ("override_redirect", c_int),
                ("screen", c_void_p)]

def name_of(d, w):
    p = c_char_p()
    if x11.XFetchName(d, w, ctypes.byref(p)) and p.value:
        try:
            return p.value.decode('utf-8', 'replace')
        finally:
            x11.XFree(p)
    return ""

def class_of(d, w):
    hint = XClassHint()
    ctypes.memset(ctypes.byref(hint), 0, ctypes.sizeof(hint))
    if x11.XGetClassHint(d, w, ctypes.byref(hint)):
        # Leak the strings (one-shot probe) to avoid the free crash.
        res = hint.res_class.decode('utf-8', 'replace') if hint.res_class else ""
        return res
    return ""

def geom(d, w):
    root = c_ulong(); x = c_int(); y = c_int(); ww = c_uint(); hh = c_uint(); bw = c_uint(); dp = c_uint()
    if x11.XGetGeometry(d, w, ctypes.byref(root), ctypes.byref(x), ctypes.byref(y), ctypes.byref(ww), ctypes.byref(hh), ctypes.byref(bw), ctypes.byref(dp)):
        return (x.value, y.value, ww.value, hh.value)
    return None

def map_state(d, w):
    attrs = XWindowAttributes()
    if x11.XGetWindowAttributes(d, w, ctypes.byref(attrs)):
        return attrs.map_state, attrs.override_redirect
    return -1, 0

def dump(d, w, parent=0, depth=0):
    if depth > 6:
        return
    root = c_ulong(); par = c_ulong(); children = P(c_ulong)(); n = c_uint()
    if not x11.XQueryTree(d, w, ctypes.byref(root), ctypes.byref(par), ctypes.byref(children), ctypes.byref(n)):
        return
    nm = name_of(d, w)
    cls = class_of(d, w)
    g = geom(d, w)
    ms, orr = map_state(d, w)
    state = {0: 'IsUnmapped', 1: 'IsUnviewable', 2: 'IsViewable'}.get(ms, str(ms))
    if nm or cls or (g and g[2] > 100):
        par_info = f"parent=0x{par.value:X}" if par.value else "parent=0"
        print("  " * depth + f"0x{w:X} name='{nm}' class='{cls}' geom={g} {state} {par_info}{' OVERRIDE-REDIRECT' if orr else ''}")
    for i in range(n.value):
        dump(d, children[i], w, depth + 1)
    if children:
        x11.XFree(children)

d = x11.XOpenDisplay(None)
if not d:
    print("cannot open display"); sys.exit(1)
root = x11.XRootWindow(d, x11.XDefaultScreen(d))
print(f"root=0x{root:X} DISPLAY={os.environ.get('DISPLAY','?')}")
dump(d, root)