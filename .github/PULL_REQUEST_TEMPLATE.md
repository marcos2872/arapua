## O que muda

<!-- O comportamento novo, em uma ou duas frases. -->

## Por quê

<!-- O problema que isso resolve. Se muda comportamento, aponte o documento em specs/001-arapua/. -->

## Como conferir

<!-- Passos, `ARAPUA_*` usados, o que olhar na tela. -->

## Checklist

- [ ] `make check` verde (fmt + clippy + testes)
- [ ] teste na crate onde mora a regra (`core-state`, `git-repo`, `terminal`), quando aplicável
- [ ] documentação atualizada (`docs/`, `specs/001-arapua/`, `AGENTS.md`) se o comportamento mudou
- [ ] sem `unsafe`, sem cor/medida fora de `theme.rs`, ids de UI únicos
