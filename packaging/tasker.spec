Name:           tasker
Version:        %{tasker_version}
Release:        1
Summary:        Native process, service and resource monitor
License:        LicenseRef-Tasker
URL:            https://github.com/dvislobokov/tasker
ExclusiveArch:  x86_64
Requires:       libvulkan.so.1()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libfontconfig.so.1()(64bit)
Requires:       libX11-xcb.so.1()(64bit)

%description
Tasker shows processes, hardware usage, services, network connections,
startup items and system logs in a single desktop window.

%install
install -d "%{buildroot}"
cp -a "%{tasker_stage}/usr" "%{buildroot}/"

%files
%{_bindir}/tasker
%{_datadir}/applications/tasker.desktop
%{_datadir}/icons/hicolor/scalable/apps/tasker.svg
%{_datadir}/doc/tasker
%{_datadir}/licenses/tasker
