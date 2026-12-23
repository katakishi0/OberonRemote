# Checklist — v1.2.0

- [x] **T1 — Reproduzir estados da UI**
  - Aceite: previews-base de Ajuda, Início, Configurações e toast, em 1280×820/1040×540; confirmar temas e `reduce_motion` disponíveis.
  - Verificado: previews base e finais em PT/EN, tamanhos normal/compacto, cinco temas e movimento ligado/desligado; PNGs revisados em `/tmp/oberon-v120/final/`.
- [x] **T2 — Ajuda, atividade e revisão de texto** (`help-layout-copy`)
  - Aceite: ícone e texto têm respiro; `ATIVIDADE` não encosta nas métricas/gráfico; textos visíveis PT-BR/EN revisados; sem métrica de perda de pacotes nova.
  - Verificado: previews PT/EN e 1280×820/1040×540, auditoria de copy e `git diff --check`; protocolo e métricas preservados.
- [x] **T3 — Dicas contextuais** (`settings-explainers`)
  - Aceite: cada configuração técnica prioritária tem `i` com explicação PT/EN; foco de teclado disponível; comportamento/defaults intactos.
  - Verificado: previews de Configurações/Experimental PT/EN; helper de foco com `Sense::click`, tooltip por hover e exibição explícita no foco; valores/defaults preservados.
- [x] **T4 — Toast mais limpo** (`toast-notification`)
  - Aceite: toast de sucesso não mostra `ws://`; acento verde é discreto; timer/hover/dismiss e mensagens de erro continuam funcionais.
  - Verificado: captura real de sucesso após reposicionamento, sem sobreposição aos indicadores; mensagens de erro, pausa do timer e dismiss preservados.
- [x] **T5 — Superfícies de vidro** (`glass-surfaces`)
  - Aceite: cartões designados deixam ver suavemente o fundo ou usam alternativa aprovada; foreground/controles permanecem nítidos e contrastantes.
  - Verificado: alternativa translúcida aprovada para egui, sem dependência nova; screenshots de Início/Ajuda/Configurações nos cinco temas revisados.
- [x] **T6 — Fundo e E por tema** (`theme-motion-identity`)
  - Aceite: fundo usa mais de uma forma/movimento suave coerente com a paleta; logo E acompanha o acento; movimento reduzido mantém frame estático.
  - Verificado: cinco temas, logo/alpha e pares early/late; canvas de fundo estático em reduced-motion. Diferenças full-frame remanescentes ficam nos controles sintéticos do demo e na borda do frame.
- [x] **T7 — Revisão visual integrada**
  - Aceite: sem colisões/cortes em 1280×820 e 1040×540; tooltips visíveis; toast consistente; cinco temas legíveis; reduced-motion respeitado.
  - Verificado: 26 previews revisados; captura final do toast 1280×820; layouts compactos e paletas revisados.
- [x] **T8 — Validação técnica e fechamento local**
  - Aceite: fmt, Clippy estrito, testes, builds release Linux/Windows GNU e diff check aprovados; specs atualizadas.
  - Verificado: fmt, Clippy, 12 testes unitários, 8 de integração, builds release Linux e Windows GNU, `git diff --check`; cinco specs e mapa de capacidades atualizados.
  - Publicação: autorizada pelo usuário; a tag `v1.2.0` aciona CI para gerar o ZIP Linux, ZIP Windows portátil e instalador Windows e anexá-los à release.

## Próxima iteração — pedido 2026-12-23

- [x] **N1 — Movimento refinado** (`motion-polish`)
  - Aceite: transições e microinterações mais consistentes, sem flicker e com `reduce_motion` instantâneo/estático.
  - Verificado: movimento normal/reduzido e telas revisados; fmt, Clippy estrito, 16 testes unitários, 8 de integração e builds Linux ARM64/Windows x64 GNU aprovados.
- [ ] **N2 — Paleta de comandos `Ctrl/Cmd+K`** (`quick-command-palette`)
  - Aceite: busca PT/EN, navegação, servidor start/stop, copiar endereço, setas/Enter/Escape/foco; não intercepta campo de texto, rebinding ou modal.
  - Verificado parcialmente: busca/seleção têm testes unitários; preview com resultados foi revisado. Smoke sintético em Xvfb não foi conclusivo sem window manager; falta confirmar interação de teclado em janela real.
- [x] **N3 — README inglês renovado** (`project-readme`)
  - Aceite: visão clara do fluxo PC→Xbox, escolha Rust com trade-offs, instalações/build/test, recursos confirmados, screenshots, créditos/licença.
  - Verificado: conteúdo inglês revisado, “Why Rust?” com trade-offs, screenshots e links locais conferidos; sem placeholders de plataforma.
- [x] **N4 — Validação integrada**
  - Aceite: fmt, Clippy estrito, testes, Linux ARM64 host, Windows x64 GNU, screenshots legíveis e `git diff --check`.
  - Verificado: fmt/check, Clippy estrito, 16 testes unitários, 8 de integração, build release no host Linux ARM64, build release Windows x64 GNU, versão 1.2.0, PE Windows confirmado por `file`, screenshots legíveis, README com links conferidos e `git diff --check` aprovados.
  - Limitação: o executável Windows não foi executado neste host Linux; smoke de teclado real permanece pendente conforme N2.
  - Sem commit, push, tag ou release nesta iteração; alterações permanecem locais.
