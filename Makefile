# arapua — atalhos de desenvolvimento
#
# `make` lista os alvos. O app é o binário `arapua` (crates/arapua).

CARGO ?= cargo
PKG   ?= arapua

.DEFAULT_GOAL := help

.PHONY: help dev watch build release desktop shell fmt fmt-check lint test check bench quadro deps zmx fonte coverage coverage-check clean release-bin stage package-deb package-rpm package-appimage package-flatpak packages

help: ## lista os alvos disponíveis
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk 'BEGIN{FS=":.*?## "}{printf "  \033[36m%-10s\033[0m %s\n", $$1, $$2}'

dev: ## roda o app em modo dev (recompila ao iniciar)
	$(CARGO) run -p $(PKG)

watch: ## roda em modo dev com hot reload (reinicia ao salvar)
	@command -v cargo-watch >/dev/null 2>&1 \
		|| { printf 'cargo-watch não encontrado. Instale com:\n  cargo install cargo-watch\n'; exit 1; }
	$(CARGO) watch -q -c -w crates -w Cargo.toml -x 'run -p $(PKG)'

build: ## compila em debug
	$(CARGO) build -p $(PKG)

release: desktop fonte ## compila otimizado e instala o .desktop, o ícone, a fonte e o OSC 7
	$(CARGO) build -p $(PKG) --release

# Ícone da janela no Wayland: o compositor não recebe ícone do cliente, resolve pelo `app_id`
# ("arapua", app.rs) -> `arapua.desktop` -> `Icon=` -> tema de ícones. O GPUI só expõe `app_id`
# (WindowOptions não tem ícone), então sem estes dois arquivos a janela cai no ícone genérico.
DESKTOP_DIR := $(HOME)/.local/share/applications
ICON_DIR    := $(HOME)/.local/share/icons/hicolor/scalable/apps
ICON_THEME  := $(HOME)/.local/share/icons/hicolor
EXEC_PATH   := $(CURDIR)/target/release/$(PKG)

# Integração de prompt: o diretório da aba (e o do Ghostty/kitty) só chega por `OSC 7`, que quem
# emite é o shell. Sem isto a aba reabre na raiz da worktree depois de reiniciar a máquina.
# O `%` sai antes do espaço (`%25` primeiro) porque o scanner desfaz todo `%XX`: na outra ordem um
# diretório com `%` na pasta chegaria torto. `\%` no padrão porque no zsh o `%` solto na substituição
# não casa o literal. No bash o `PROMPT_COMMAND` pode ser array (5.1+): append quando for,
# concatenação quando não for.
shell: ## instala a integração de prompt (OSC 7) no rc do seu shell
	@rc=""; case "$$(basename "$${SHELL:-sh}")" in \
		zsh) rc="$(HOME)/.zshrc" ;; \
		bash) rc="$(HOME)/.bashrc" ;; \
		*) rc="$(HOME)/.profile" ;; \
	esac; \
	inicio='# >>> arapua: diretório do shell (OSC 7) >>>'; \
	fim='# <<< arapua: diretório do shell (OSC 7) <<<'; \
	if grep -qF "$$inicio" "$$rc" 2>/dev/null; then \
		if grep -qF '\%/%25' "$$rc"; then \
			echo "shell: integração já está em $$rc"; \
			exit 0; \
		fi; \
		# Bloco de versão anterior (sem o escape do `%`): sai e o novo entra no lugar, senão quem \
		# já rodou `make shell` fica com o bug para sempre. Sem o marcador de fim, não mexe. \
		if ! grep -qF "$$fim" "$$rc"; then \
			echo "shell: bloco antigo sem marcador de fim em $$rc — remova o trecho à mão"; \
			exit 1; \
		fi; \
		awk -v a="$$inicio" -v b="$$fim" '$$0==a{skip=1;next} skip&&$$0==b{skip=0;next} !skip' "$$rc" > "$$rc.arapua" && mv "$$rc.arapua" "$$rc"; \
	fi; \
	{ \
		echo ""; \
		echo "$$inicio"; \
		echo '# O diretório da aba (OSC 7): é o que faz ela reabrir onde você estava.'; \
		echo '_arapua_cwd() {'; \
		echo '    local dir=$${PWD//\%/%25}'; \
		echo '    dir=$${dir// /%20}'; \
		echo '    printf "\033]7;file://%s%s\033\\" "$${HOST:-$$HOSTNAME}" "$$dir"'; \
		echo '}'; \
		case "$$(basename "$${SHELL:-sh}")" in \
			zsh) echo 'autoload -Uz add-zsh-hook 2>/dev/null && add-zsh-hook precmd _arapua_cwd' ;; \
			bash) echo 'if [[ "$${PROMPT_COMMAND@a}" == *a* ]]; then PROMPT_COMMAND+=(_arapua_cwd); else PROMPT_COMMAND="_arapua_cwd$${PROMPT_COMMAND:+;$${PROMPT_COMMAND}}"; fi' ;; \
			*) echo '_arapua_cwd' ;; \
		esac; \
		echo '# <<< arapua: diretório do shell (OSC 7) <<<'; \
	} >> "$$rc"; \
	echo "shell: integração instalada em $$rc (vale no próximo shell)"

desktop: shell ## instala o .desktop, o ícone, o handler de `arapua://` e a integração de prompt
	@mkdir -p "$(DESKTOP_DIR)" "$(ICON_DIR)"
	@install -m 644 branding/arapua-icon.svg "$(ICON_DIR)/arapua.svg"
	@{ \
		echo '[Desktop Entry]'; \
		echo 'Type=Application'; \
		echo 'Name=arapua'; \
		echo 'Exec=$(EXEC_PATH) %u'; \
		echo 'Icon=arapua'; \
		echo 'Terminal=false'; \
		echo 'Categories=Development;'; \
		echo 'MimeType=x-scheme-handler/arapua;'; \
	} > "$(DESKTOP_DIR)/arapua.desktop"
	@xdg-mime default arapua.desktop x-scheme-handler/arapua >/dev/null 2>&1 \
		&& echo "desktop: arapua:// registrado (xdg-mime)" \
		|| echo "desktop: rode `xdg-mime default arapua.desktop x-scheme-handler/arapua` para registrar arapua://"
	@if [ -f "$(ICON_THEME)/index.theme" ]; then \
		gtk-update-icon-cache -f -t "$(ICON_THEME)" >/dev/null 2>&1 || true; \
	fi
	@echo "desktop: $(DESKTOP_DIR)/arapua.desktop -> $(EXEC_PATH)"

# Empacotamento Linux: reaproveita o binário release, o desktop e o ícone da marca. Os alvos
# exigem a ferramenta de cada formato (`dpkg-deb`, `rpmbuild`, `appimagetool`, `flatpak-builder`).
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
DIST    := dist
ARCH    := $(shell uname -m)
DEB_ARCH := $(if $(filter x86_64,$(ARCH)),amd64,$(if $(filter aarch64 arm64,$(ARCH)),arm64,$(ARCH)))
STAGE   := $(DIST)/stage

release-bin:
	$(CARGO) build -p $(PKG) --release --bin $(PKG)

stage: release-bin
	@rm -rf "$(STAGE)"; mkdir -p "$(STAGE)/usr/bin" "$(STAGE)/usr/share/applications" "$(STAGE)/usr/share/icons/hicolor/scalable/apps"
	@install -m 755 "target/release/$(PKG)" "$(STAGE)/usr/bin/$(PKG)"
	@install -m 644 branding/arapua-icon.svg "$(STAGE)/usr/share/icons/hicolor/scalable/apps/arapua.svg"
	@{ \
		echo '[Desktop Entry]'; \
		echo 'Type=Application'; \
		echo 'Name=arapua'; \
		echo 'Comment=Centro de comando para agentes de código em terminal persistente'; \
		echo 'Exec=arapua %u'; \
		echo 'Icon=arapua'; \
		echo 'Terminal=false'; \
		echo 'Categories=Development;'; \
		echo 'MimeType=x-scheme-handler/arapua;'; \
	} > "$(STAGE)/usr/share/applications/arapua.desktop"
	@mkdir -p "$(STAGE)/usr/share/doc/arapua"
	@install -m 644 LICENSE-MIT LICENSE-APACHE "$(STAGE)/usr/share/doc/arapua/" 2>/dev/null || true

package-deb: stage ## gera dist/arapua_<versão>_<arch>.deb (dpkg-deb)
	@command -v dpkg-deb >/dev/null 2>&1 || { echo 'package-deb: instale dpkg-dev'; exit 1; }
	@rm -rf "$(DIST)/deb"; cp -a "$(STAGE)" "$(DIST)/deb"
	@mkdir -p "$(DIST)/deb/DEBIAN"; \
	{ \
		echo 'Package: arapua'; \
		echo 'Version: $(VERSION)'; \
		echo 'Section: devel'; \
		echo 'Priority: optional'; \
		echo 'Architecture: $(DEB_ARCH)'; \
		echo 'Maintainer: arapua <arapua@localhost>'; \
		echo 'Depends: libc6, libwayland-client0, libxkbcommon0, libxkbcommon-x11-0, libfontconfig1, libfreetype6, libvulkan1, libx11-6'; \
		echo 'Description: Centro de comando nativo para agentes de codigo'; \
		echo ' Terminal GPU com worktrees, sessoes persistentes (zmx) e presenca de agentes.'; \
	} > "$(DIST)/deb/DEBIAN/control"; \
	dpkg-deb --root-owner-group --build "$(DIST)/deb" "$(DIST)/arapua_$(VERSION)_$(DEB_ARCH).deb"
	@echo "deb: $(DIST)/arapua_$(VERSION)_$(DEB_ARCH).deb"

package-rpm: stage ## gera dist/arapua-<versão>-1.<arch>.rpm (rpmbuild)
	@command -v rpmbuild >/dev/null 2>&1 || { echo 'package-rpm: instale rpm-build'; exit 1; }
	@rm -rf "$(DIST)/rpmbuild"; mkdir -p "$(DIST)/rpmbuild/SPECS" "$(DIST)/rpmbuild/RPMS"
	@{ \
		echo 'Name: arapua'; \
		echo 'Version: $(VERSION)'; \
		echo 'Release: 1'; \
		echo 'Summary: Centro de comando nativo para agentes de codigo'; \
		echo 'License: MIT OR Apache-2.0'; \
		echo '%description'; \
		echo 'Terminal GPU com worktrees, sessoes persistentes (zmx) e presenca de agentes.'; \
		echo '%install'; \
		echo 'mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/icons/hicolor/scalable/apps %{buildroot}/usr/share/doc/arapua'; \
		echo 'cp -a $(CURDIR)/$(STAGE)/. %{buildroot}/'; \
		echo '%files'; \
		echo '/usr/bin/arapua'; \
		echo '/usr/share/applications/arapua.desktop'; \
		echo '/usr/share/icons/hicolor/scalable/apps/arapua.svg'; \
		echo '%dir /usr/share/doc/arapua'; \
		echo '/usr/share/doc/arapua/LICENSE-APACHE'; \
		echo '/usr/share/doc/arapua/LICENSE-MIT'; \
	} > "$(DIST)/rpmbuild/SPECS/arapua.spec"
	rpmbuild -bb --define "_topdir $(CURDIR)/$(DIST)/rpmbuild" "$(DIST)/rpmbuild/SPECS/arapua.spec"
	@cp "$(DIST)"/rpmbuild/RPMS/*/*.rpm "$(DIST)/" 2>/dev/null || true
	@echo "rpm: $(DIST)"

package-appimage: release-bin ## gera dist/arapua-<versão>-<arch>.AppImage (appimagetool)
	@command -v appimagetool >/dev/null 2>&1 || { echo 'package-appimage: instale appimagetool'; exit 1; }
	@rm -rf "$(DIST)/Arapua.AppDir"; mkdir -p "$(DIST)/Arapua.AppDir/usr/bin" "$(DIST)/Arapua.AppDir/usr/share/icons/hicolor/scalable/apps"
	@install -m 755 "target/release/$(PKG)" "$(DIST)/Arapua.AppDir/usr/bin/$(PKG)"
	@install -m 644 branding/arapua-icon.svg "$(DIST)/Arapua.AppDir/arapua.svg"
	@printf '#!/bin/sh\nexec "$$APPDIR/usr/bin/arapua" "$$@"\n' > "$(DIST)/Arapua.AppDir/AppRun"; chmod +x "$(DIST)/Arapua.AppDir/AppRun"
	@printf '[Desktop Entry]\nType=Application\nName=arapua\nExec=arapua %%u\nIcon=arapua\nTerminal=false\nCategories=Development;\nMimeType=x-scheme-handler/arapua;\n' > "$(DIST)/Arapua.AppDir/arapua.desktop"
	@ln -sf arapua.svg "$(DIST)/Arapua.AppDir/.DirIcon"
	ARCH="$(ARCH)" appimagetool "$(DIST)/Arapua.AppDir" "$(DIST)/arapua-$(VERSION)-$(ARCH).AppImage"
	@echo "appimage: $(DIST)/arapua-$(VERSION)-$(ARCH).AppImage"

package-flatpak: ## constrói o Flatpak com packaging/flatpak/org.arapua.Arapua.yml
	@command -v flatpak-builder >/dev/null 2>&1 || { echo 'package-flatpak: instale flatpak-builder e o runtime org.freedesktop.Sdk 24.08'; exit 1; }
	flatpak-builder --force-clean --repo="$(DIST)/flatpak-repo" "$(DIST)/flatpak-build" packaging/flatpak/org.arapua.Arapua.yml
	flatpak build-bundle "$(DIST)/flatpak-repo" "$(DIST)/arapua-$(VERSION).flatpak" org.arapua.Arapua
	@echo "flatpak: $(DIST)/arapua-$(VERSION).flatpak"

packages: package-deb package-rpm package-appimage package-flatpak ## gera todos os pacotes Linux

fmt: ## formata o código
	$(CARGO) fmt --all

fmt-check: ## confere a formatação sem alterar
	$(CARGO) fmt --all -- --check

lint: ## clippy com warnings como erro
	$(CARGO) clippy --workspace --all-targets -- -D warnings

test: ## roda os testes
	$(CARGO) test --workspace

check: fmt-check lint test ## fmt + clippy + testes (antes de commitar)

# Desempenho: `bench` mede as crates de domínio sem display (roda no CI); `quadro` mede o quadro
# real do app com uma TUI sintética e precisa de display (Wayland ou X11). Os números de
# referência e o que cada teste cobre estão em `docs/desempenho.md`.
bench: ## mede o caminho quente das crates de domínio (release, sem display)
	$(CARGO) test --release -p terminal -p sessions -p core-state -p persistence \
		--test desempenho -- --ignored --nocapture

QUADRO_ARGS ?= --cenario 3
quadro: build ## mede o quadro do app com TUI sintética (QUADRO_ARGS="--cenario 1..4")
	./tools/desempenho/quadro.sh $(QUADRO_ARGS)

# zmx: sessões persistentes (specs/001-arapua/fase-4-plano.md §2). Release publicado, com
# sha256 conferido; compilar da fonte puxaria o ghostty por git para chegar no mesmo binário.
ZMX_VERSION := 1.0.2
ZMX_SHA256  := 2b749b04da1f09a60d08b296b0cb530408f45673bd1e26d6c004b7d96d36f4dd
ZMX_BIN     := $(HOME)/.local/share/arapua/bin/zmx

zmx: ## instala o zmx empacotado em ~/.local/share/arapua/bin (sessões persistentes)
	@if [ -x "$(ZMX_BIN)" ] && "$(ZMX_BIN)" version 2>/dev/null | grep -q '$(ZMX_VERSION)'; then \
		echo "zmx $(ZMX_VERSION): já instalado em $(ZMX_BIN)"; \
		exit 0; \
	fi; \
	case "$$(uname -m)" in \
		x86_64) alvo=linux-x86_64 ;; \
		aarch64|arm64) alvo=linux-aarch64 ;; \
		*) echo "zmx: arquitetura $$(uname -m) sem pacote publicado"; exit 1 ;; \
	esac; \
	dir=$$(mktemp -d); \
	trap 'rm -rf "$$dir"' EXIT; \
	echo "baixando zmx $(ZMX_VERSION) ($$alvo)..."; \
	curl -fsSL -o "$$dir/zmx.tar.gz" \
		"https://github.com/neurosnap/zmx/releases/download/v$(ZMX_VERSION)/zmx-$(ZMX_VERSION)-$$alvo.tar.gz" || exit 1; \
	echo "$(ZMX_SHA256)  $$dir/zmx.tar.gz" | sha256sum -c --quiet - || { \
		echo "zmx: sha256 não confere, nada foi instalado"; exit 1; }; \
	tar -xzf "$$dir/zmx.tar.gz" -C "$$dir" || exit 1; \
	mkdir -p "$(dir $(ZMX_BIN))"; \
	install -m 755 "$$dir/zmx" "$(ZMX_BIN)"; \
	echo "zmx $(ZMX_VERSION) instalado em $(ZMX_BIN)"

# Fonte das TUIs (Nerd Font): o app não embute fonte nenhuma, quem resolve o ícone é o
# fontconfig. Sem ela, superfile/lazygit/nvim mostram buraco onde deveria ter ícone. O `.tar.xz`
# tem os mesmos arquivos do `.zip` de 133 MB; só os quatro estilos usados saem de lá.
FONTE_VERSION := 3.5.1
FONTE_SHA256  := 04d5e8f903693f9dd13e16f867e994834e681eb3c72c0d337a770dcda09010cf
FONTE_DIR     := $(HOME)/.local/share/fonts/JetBrainsMonoNerdFont

fonte: ## instala a JetBrainsMono Nerd Font (ícones de TUI) em ~/.local/share/fonts
	@if fc-list 2>/dev/null | grep -qi 'JetBrainsMono Nerd Font'; then \
		echo "JetBrainsMono Nerd Font: já instalada"; \
		exit 0; \
	fi; \
	for p in curl tar xz fc-cache; do \
		command -v $$p >/dev/null 2>&1 || { echo "fonte: $$p não encontrado no PATH"; exit 1; }; \
	done; \
	dir=$$(mktemp -d); \
	trap 'rm -rf "$$dir"' EXIT; \
	echo "baixando JetBrainsMono Nerd Font $(FONTE_VERSION)..."; \
	curl -fsSL -o "$$dir/fonte.tar.xz" \
		"https://github.com/ryanoasis/nerd-fonts/releases/download/v$(FONTE_VERSION)/JetBrainsMono.tar.xz" || exit 1; \
	echo "$(FONTE_SHA256)  $$dir/fonte.tar.xz" | sha256sum -c --quiet - || { \
		echo "fonte: sha256 não confere, nada foi instalado"; exit 1; }; \
	mkdir -p "$(FONTE_DIR)"; \
	tar -xJf "$$dir/fonte.tar.xz" -C "$(FONTE_DIR)" \
		JetBrainsMonoNerdFont-Regular.ttf JetBrainsMonoNerdFont-Bold.ttf \
		JetBrainsMonoNerdFont-Italic.ttf JetBrainsMonoNerdFont-BoldItalic.ttf || exit 1; \
	fc-cache -f "$(FONTE_DIR)" >/dev/null 2>&1; \
	echo "fonte: JetBrainsMono Nerd Font $(FONTE_VERSION) em $(FONTE_DIR)"

deps: zmx fonte ## confere as dependências de sistema do GPUI, o Zig do libghostty-vt e a fonte
	@missing=""; \
	for p in wayland-client xkbcommon xkbcommon-x11 vulkan x11 fontconfig freetype2; do \
		pkg-config --exists $$p || missing="$$missing $$p"; \
	done; \
	if ! zig version 2>/dev/null | grep -q '^0.17'; then \
		printf 'zig 0.17.x não encontrado no PATH (a crate ghostty-vt compila o libghostty-vt).\n'; \
		printf 'baixe o tarball em https://ziglang.org/download/ e ligue `zig` no PATH\n'; \
		exit 1; \
	fi; \
	if [ -z "$$missing" ]; then \
		echo "dependências de sistema: ok (zig $$(zig version))"; \
	else \
		printf 'faltando no pkg-config:%s\n\nno Fedora:\n  sudo dnf install fontconfig-devel freetype-devel wayland-devel libxkbcommon-devel vulkan-loader-devel libX11-devel\n' "$$missing"; \
		exit 1; \
	fi

coverage: ## cobertura de linhas por crate (cargo-llvm-cov)
	@command -v cargo-llvm-cov >/dev/null 2>&1 \
		|| { printf 'cargo-llvm-cov não encontrado. Instale com:\n  rustup component add llvm-tools-preview\n  cargo install cargo-llvm-cov\n'; exit 1; }
	$(CARGO) llvm-cov --workspace --summary-only

# A UI do GPUI não roda sem display, então fica fora da métrica; exige 80% do resto.
coverage-check: ## falha se a cobertura das crates de domínio ficar abaixo de 80%
	@command -v cargo-llvm-cov >/dev/null 2>&1 \
		|| { printf 'cargo-llvm-cov não encontrado. Instale com:\n  rustup component add llvm-tools-preview\n  cargo install cargo-llvm-cov\n'; exit 1; }
	$(CARGO) llvm-cov --workspace --summary-only \
		--ignore-filename-regex 'crates/arapua/src' --fail-under-lines 80

clean: ## remove os artefatos de build
	$(CARGO) clean
