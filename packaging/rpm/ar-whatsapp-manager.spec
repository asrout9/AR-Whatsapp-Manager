Name:           ar-whatsapp-manager
Version:        0.1.0
Release:        1%{?dist}
Summary:        Multi-account WhatsApp Web manager for GNOME (CEF/Chromium engine)

License:        MIT OR Apache-2.0
URL:            https://github.com/ar-whatsapp-manager
Source0:        %{name}-%{version}.tar.gz

# CEF (Chromium Embedded Framework) ships its own libcef.so + resources inside
# %{_libdir}/%{name}; it does NOT use the system WebKitGTK. Runtime deps are the
# GTK4 stack CEF links against plus the desktop integration portals.
BuildRequires:  gcc
BuildRequires:  pkgconfig(gtk4)
BuildRequires:  cargo
BuildRequires:  nodejs
BuildRequires:  npm

Requires:       gtk4
Requires:       glibc
Requires:       libgcc
Requires:       libstdc++
Requires:       xdg-utils
Requires:       dbus
Requires:       pipewire
Requires:       xdg-desktop-portal
Requires:       xdg-desktop-portal-gtk
Requires:       hicolor-icon-theme

%description
AR WhatsApp Manager is a native GNOME application for managing multiple
WhatsApp Web accounts with isolated sessions, instant switching, and deep
Linux integration.

Each account runs in its own isolated Chromium (CEF) profile, so cookies,
localStorage and sessions never leak between accounts. Voice/video calls use
real WebRTC (getUserMedia / getDisplayMedia) provided by the bundled CEF
runtime (Chromium 154).

%prep
%autosetup -n %{name}-%{version}

%build
# Build the React frontend (vite only; tsc strict-mode is not part of the
# release pipeline).
npm ci
npx vite build

# Build the Rust backend on the CEF runtime. CEF resources are populated into
# the target dir by cef-dll-sys during the build.
export CARGO_TARGET_DIR="%{_builddir}/%{name}-%{version}/target"
cargo build --release --bin ar-whatsapp-manager

%install
APP_DIR=%{buildroot}%{_libdir}/%{name}
mkdir -p "$APP_DIR"

# Real binary (CEF resolves libcef.so + resources relative to the exe dir).
install -m 755 target/release/ar-whatsapp-manager "$APP_DIR/ar-whatsapp-manager"

# Copy the CEF runtime that cef-dll-sys downloaded/prepared. The source dir is
# discovered via the build script output (cef_linux_x86_64). Only the runtime
# files are shipped (build-time headers/cmake/CREDITS are omitted).
CEF_SRC=$(dirname "$(find target -name libcef.so -print -quit)")
for f in libcef.so icudtl.dat resources.pak chrome_100_percent.pak \
         chrome_200_percent.pak v8_context_snapshot.bin chrome-sandbox \
         libvk_swiftshader.so libvulkan.so.1 vk_swiftshader_icd.json; do
  if [ -e "$CEF_SRC/$f" ]; then
    install -m 755 "$CEF_SRC/$f" "$APP_DIR/$f"
  fi
done
# Locales (CEF requires the locales dir next to the exe).
mkdir -p "$APP_DIR/locales"
cp -a "$CEF_SRC/locales/." "$APP_DIR/locales/"

# The CEF sandbox helper must be setuid root so Chromium can drop privileges.
chmod 4755 "$APP_DIR/chrome-sandbox"

# Wrapper on $PATH that points LD_LIBRARY_PATH at the private libdir and execs
# the real binary (so std::env::current_exe() resolves to the bundled exe and
# CEF finds its resources next to it).
mkdir -p %{buildroot}%{_bindir}
cat > %{buildroot}%{_bindir}/%{name} <<'EOF'
#!/bin/sh
# Wrapper for the CEF-bundled AR WhatsApp Manager.
APP_DIR="%{_libdir}/%{name}"
export LD_LIBRARY_PATH="$APP_DIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$APP_DIR/ar-whatsapp-manager" "$@"
EOF
chmod 755 %{buildroot}%{_bindir}/%{name}

# Desktop entry.
mkdir -p %{buildroot}%{_datadir}/applications
install -m 644 packaging/desktop/ar-whatsapp-manager.desktop \
  %{buildroot}%{_datadir}/applications/

# Icons (single source PNG scaled to the standard hicolor sizes).
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
install -m 644 packaging/icons/ar-whatsapp-manager.svg \
  %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/ 2>/dev/null || true
for size in 16 32 48 64 128 256 512; do
  mkdir -p %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps
  install -m 644 src-tauri/icons/icon.png \
    %{buildroot}%{_datadir}/icons/hicolor/${size}x${size}/apps/%{name}.png
done

%files
%defattr(-,root,root,-)
%{_bindir}/%{name}
%attr(4755,root,root) %{_libdir}/%{name}/chrome-sandbox
%{_libdir}/%{name}/ar-whatsapp-manager
%{_libdir}/%{name}/libcef.so
%{_libdir}/%{name}/icudtl.dat
%{_libdir}/%{name}/resources.pak
%{_libdir}/%{name}/chrome_100_percent.pak
%{_libdir}/%{name}/chrome_200_percent.pak
%{_libdir}/%{name}/v8_context_snapshot.bin
%{_libdir}/%{name}/libvk_swiftshader.so
%{_libdir}/%{name}/libvulkan.so.1
%{_libdir}/%{name}/vk_swiftshader_icd.json
%{_libdir}/%{name}/locales/
%{_datadir}/applications/%{name}.desktop
%{_datadir}/icons/hicolor/*/apps/%{name}.png
%{_datadir}/icons/hicolor/scalable/apps/%{name}.svg

%post
# Refresh icon/desktop caches after (un)install.
/bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
if [ -x %{_bindir}/gtk-update-icon-cache ]; then
  %{_bindir}/gtk-update-icon-cache -q %{_datadir}/icons/hicolor &>/dev/null || :
fi
if [ -x %{_bindir}/update-desktop-database ]; then
  %{_bindir}/update-desktop-database -q %{_datadir}/applications &>/dev/null || :
fi

%postun
if [ $1 -eq 0 ]; then
  /bin/touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
  if [ -x %{_bindir}/gtk-update-icon-cache ]; then
    %{_bindir}/gtk-update-icon-cache -q %{_datadir}/icons/hicolor &>/dev/null || :
  fi
  if [ -x %{_bindir}/update-desktop-database ]; then
    %{_bindir}/update-desktop-database -q %{_datadir}/applications &>/dev/null || :
  fi
fi

%changelog
* Sun Nov 22 2026 AR WhatsApp Manager Team <team@ar-whatsapp-manager.io> - 0.1.0-1
- Initial release: CEF/Chromium 154 engine, multi-account isolation, WebRTC calls.