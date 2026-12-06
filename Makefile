# arapua — atalhos de desenvolvimento
#
# `make` lista os alvos. O app é o binário `arapua` (crates/arapua).

CARGO ?= cargo
PKG   ?= arapua

.DEFAULT_GOAL := help

.PHONY: help dev watch build release fmt fmt-check lint test check deps coverage coverage-check clean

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

release: ## compila otimizado
	$(CARGO) build -p $(PKG) --release

fmt: ## formata o código
	$(CARGO) fmt --all

fmt-check: ## confere a formatação sem alterar
	$(CARGO) fmt --all -- --check

lint: ## clippy com warnings como erro
	$(CARGO) clippy --workspace --all-targets -- -D warnings

test: ## roda os testes
	$(CARGO) test --workspace

check: fmt-check lint test ## fmt + clippy + testes (antes de commitar)

deps: ## confere as dependências de sistema do GPUI e o Zig do libghostty-vt
	@missing=""; \
	for p in wayland-client xkbcommon vulkan x11 fontconfig freetype2; do \
		pkg-config --exists $$p || missing="$$missing $$p"; \
	done; \
	if ! zig version 2>/dev/null | grep -q '^0.17'; then \
		printf 'zig 0.17.x não encontrado no PATH (a crate ghostty-vt compila o libghostty-vt).\n'; \
		printf 'nesta máquina: ~/.local/opt/zig-x86_64-linux-0.17.1/zig, ligado em ~/.local/bin/zig\n'; \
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
