Name:           cutacuzcat
Version:        0.1.0
Release:        1%{?dist}
Summary:        Navegador web liviano y seguro (Rust/GTK/WebKitGTK)
License:        MIT
URL:            https://example.local/cutacuzcat
Source0:        %{name}-%{version}.tar.gz
BuildRequires:  rust cargo gtk3-devel webkit2gtk4.1-devel
Requires:       gtk3 webkit2gtk4.1

%description
Cutacuzcat es un navegador web liviano diseñado por Agdala (2026).
Incluye pestañas, perfiles, marcadores, bloqueador de anuncios,
notas, historial gráfico y herramientas de privacidad.

%prep
%setup -q

%build
cargo build --release

%install
install -Dm755 target/release/cutacuzcat %{buildroot}%{_bindir}/cutacuzcat
install -Dm644 assets/logo.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/cutacuzcat.png
install -Dm644 assets/logo.png %{buildroot}%{_datadir}/pixmaps/cutacuzcat.png
install -Dm644 packaging/linux/cutacuzcat.desktop %{buildroot}%{_datadir}/applications/cutacuzcat.desktop
mkdir -p %{buildroot}%{_datadir}/cutacuzcat/pdfjs
cp -r assets/pdfjs/* %{buildroot}%{_datadir}/cutacuzcat/pdfjs/

%files
%{_bindir}/cutacuzcat
%{_datadir}/icons/hicolor/256x256/apps/cutacuzcat.png
%{_datadir}/pixmaps/cutacuzcat.png
%{_datadir}/applications/cutacuzcat.desktop
%{_datadir}/cutacuzcat/pdfjs

%changelog
* Sat Dec 27 2026 Agdala <agdala.sv@gmail.com> - 0.1.0-1
- Primera versión empaquetada
