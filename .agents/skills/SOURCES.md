# Skills vendorizadas

Cópias locais, não submodules. Reinstalar = repetir o clone e copiar a pasta de skill.

| Skill | Repo | Commit | Licença |
|---|---|---|---|
| frontend-design | https://github.com/anthropics/skills | `c82f95b` | Apache-2.0 (`frontend-design/LICENSE.txt`) |
| web-design-guidelines | https://github.com/vercel-labs/agent-skills | `5a37a63` | **sem LICENSE no repo** |
| impeccable | https://github.com/pbakaus/impeccable | `b055b78` | Apache-2.0 (`impeccable/LICENSE`) |
| gpui | https://github.com/AprilNEA/gpui-skills | `3961d8c` | MIT declarada no `SKILL.md` e no README; **sem arquivo LICENSE no repo** |
| gpui-performance | https://github.com/geoffjay/claude-plugins | `0ab5ae1` | MIT (`gpui-performance/LICENSE`) |

## Como atualizar

```bash
git clone --depth 1 --filter=blob:none --sparse <repo> /tmp/x
git -C /tmp/x sparse-checkout set <caminho-da-skill>
rm -rf .agents/skills/<skill> && cp -r /tmp/x/<caminho-da-skill> .agents/skills/<skill>
```

Caminhos: `skills/frontend-design` (anthropics), `skills/web-design-guidelines` (vercel),
`.agents/skills/impeccable` (impeccable — o repo tem 942 MB, use sparse), `gpui` (gpui-skills),
`plugins/rust-gpui-developer/skills/gpui-performance` (claude-plugins).

## Atenção

`vercel-labs/agent-skills` não publica arquivo de licença. Sem licença, o padrão legal é
todos os direitos reservados: rodar localmente é uso normal, redistribuir (repositório
público) não está autorizado. Se este repo for público, tire essa pasta do git.

`AprilNEA/gpui-skills` declara MIT no frontmatter do `SKILL.md` e no README, mas o repo não
tem arquivo `LICENSE`; guarde o `SKILL.md` como veio (o frontmatter é a prova da licença).
