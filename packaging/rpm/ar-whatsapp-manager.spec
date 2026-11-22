Name:           ar-whatsapp-manager
Version:        0.1.0
Release:        1%{?dist}
Summary:        Multi-account WhatsApp Web manager for GNOME

License:        MIT OR Apache-2.0
URL:            https://github.com/ar-whatsapp-manager
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  gcc
BuildRequires:  pkgconfig(webkit2gtk-4.1)
BuildRequires:  pkgconfig(gtk4)
BuildRequires:  pkgconfig(libadwaita-1)
BuildRequires:  pkgconfig(libayatana-appindicator-gtk3)
BuildRequires:  cargo
BuildRequires:  nodejs
BuildRequires:  npm

Requires:       webkit2gtk4.1
Requires:       libayatana-appindicator-gtk3
Requires:       xdg-utils
Requires:       dbus
Requires:       pipewire
Requires:       xdg-desktop-portal
Requires:       xdg-desktop-portal-gtk

%description
AR WhatsApp Manager is a native GNOME application for managing multiple
WhatsApp Web accounts with isolated sessions, instant switching, and
deep Linux integration.

%prep
%autosetup -n %{name}-%{version}

%build
# Build frontend
npm ci
npm run build

# Build Rust backend
cargo build --release --locked

%install
mkdir -p %{buildroot}%{_bindir}
install -m 755 target/release/ar-whatsapp-manager %{buildroot}%{_bindir}/ar-whatsapp-manager

mkdir -p %{buildroot}%{_datadir}/applications
install -m 644 packaging/desktop/ar-whatsapp-manager.desktop %{buildroot}%{_datadir}/applications/

mkdir -p %{buildroot}%{_datadir}/icons/hicolor/16x16/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/32x32/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/48x48/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/64x64/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/128x128/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/256x256/apps
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/512x512/apps

install -m 644 packaging/icons/16x16.png %{buildroot}%{_datadir}/icons/hicolor/16x16/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/32x32.png %{buildroot}%{_datadir}/icons/hicolor/32x32/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/48x48.png %{buildroot}%{_datadir}/icons/hicolor/48x48/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/64x64.png %{buildroot}%{_datadir}/icons/hicolor/64x64/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/128x128.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/256x256.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/ar-whatsapp-manager.png
install -m 644 packaging/icons/512x512.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/ar-whatsapp-manager.png

%files
%{_bindir}/ar-whatsapp-manager
%{_datadir}/applications/ar-whatsapp-manager.desktop
%{_datadir}/icons/hicolor/*/apps/ar-whatsapp-manager.png

%changelog
* Fri Nov 22 2026 AR WhatsApp Manager Team <team@ar-whatsapp-manager.io> - 0.1.0-1
- Initial release