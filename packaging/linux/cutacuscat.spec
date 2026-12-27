Name:           cutacuscat
Version:        0.1.0
Release:        1%{?dist}
Summary:        Navegador web liviano y seguro (Rust/GTK/WebKitGTK)
License:        MIT
URL:            https://example.local/cutacuscat
Source0:        %{name}-%{version}.tar.gz
BuildRequires:  rust cargo gtk3-devel webkit2gtk4.1-devel
Requires:       gtk3 webkit2gtk4.1

%description
Cutacuscat es un navegador web liviano diseñado por Agdala (2026).
Incluye pestañas, perfiles, marcadores, bloqueador de anuncios,
notas, historial gráfico y herramientas de privacidad.

%prep
%setup -q

%build
cargo build --release

%install
install -Dm755 target/release/cutacuscat %{buildroot}%{_bindir}/cutacuscat
install -Dm644 assets/logo.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/cutacuscat.png
install -Dm644 packaging/linux/cutacuscat.desktop %{buildroot}%{_datadir}/applications/cutacuscat.desktop

%files
%{_bindir}/cutacuscat
%{_datadir}/icons/hicolor/256x256/apps/cutacuscat.png
%{_datadir}/applications/cutacuscat.desktop

%changelog
* Sat Dec 27 2026 Agdala <agdala.sv@gmail.com> - 0.1.0-1
- Primera versión empaquetada
