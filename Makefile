# arapua — atalhos de desenvolvimento
#
# `make` lista os alvos. O app é o binário `arapua` (crates/arapua).

CARGO ?= cargo
PKG   ?= arapua

.DEFAULT_GOAL := help

.PHONY: help dev watch build release desktop fmt fmt-check lint test check deps zmx coverage coverage-check clean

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

release: desktop ## compila otimizado e instala o .desktop e o ícone
	$(CARGO) build -p $(PKG) --release

# Ícone da janela no Wayland: o compositor não recebe ícone do cliente, resolve pelo `app_id`
# ("arapua", app.rs) -> `arapua.desktop` -> `Icon=` -> tema de ícones. O GPUI só expõe `app_id`
# (WindowOptions não tem ícone), então sem estes dois arquivos a janela cai no ícone genérico.
DESKTOP_DIR := $(HOME)/.local/share/applications
ICON_DIR    := $(HOME)/.local/share/icons/hicolor/scalable/apps
ICON_THEME  := $(HOME)/.local/share/icons/hicolor
EXEC_PATH   := $(CURDIR)/target/release/$(PKG)

desktop: ## instala o .desktop, o ícone e o handler de `arapua://` (usado pelo release)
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

fmt: ## formata o código
	$(CARGO) fmt --all

fmt-check: ## confere a formatação sem alterar
	$(CARGO) fmt --all -- --check

lint: ## clippy com warnings como erro
	$(CARGO) clippy --workspace --all-targets -- -D warnings

test: ## roda os testes
	$(CARGO) test --workspace

check: fmt-check lint test ## fmt + clippy + testes (antes de commitar)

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

deps: zmx ## confere as dependências de sistema do GPUI e o Zig do libghostty-vt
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
