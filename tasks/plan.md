# Plano de implementação — Oberon Extended Rust v1.2.0

## Objetivo

Implementar os cinco módulos aprovados no `Oberon.Extended.Rust/spec/capability-map-v1.2.0.md`, mantendo o protocolo, defaults e a release publicada `v1.1.0` intactos.

## Estratégia e ordem

1. **Reproduzir os casos visuais e definir utilitários compartilhados.** Usar `--demo --preview` em 1280×820 e 1040×540; registrar estado inicial de Ajuda, Início, Configurações, toast e logo nos cinco temas. Confirmar como `reduce_motion` afeta o frame loop.
2. **`help-layout-copy`.** Corrigir o espaçamento entre o círculo/ícone e o bloco de texto; aumentar o intervalo entre métricas, rótulo de atividade e gráfico; fazer uma revisão PT-BR/EN do texto da UI sem alterar o significado ou inventar métricas.
3. **`settings-explainers`.** Criar um pequeno affordance reutilizável de informação com tooltip em dois idiomas e foco/ativação por teclado. Acrescentar explicações sucintas às opções técnicas/avançadas listadas na spec, mantendo os controles e valores atuais.
4. **`toast-notification`.** Enxugar o toast de sucesso, retirar `ws://` do corpo e simplificar o destaque verde; manter endereço completo na Início, erros, fechamento por clique e pausa ao hover. Reduzir movimento/entrada/saída segundo a preferência atual.
5. **`glass-surfaces`.** Fazer uma prova técnica com o renderer `eframe`/`egui` existente para verificar backdrop blur sem dependência. Se não houver caminho nativo confiável e econômico, aplicar a aproximação aprovada: painéis translúcidos/tintados, gradiente sutil, contorno e sombra. Manter foreground opaco/nítido. Começar pelo helper `widgets::card` e depois alinhar os painéis desenhados manualmente.
6. **`theme-motion-identity`.** Ajustar o fundo para compor formas/orbes/ribbons lentos que usem as cores do tema; manter a cena determinística/estática quando `reduce_motion` estiver ligado. Recolorir só os pixels de destaque do E do logo para a cor de acento ativa, preservando alpha, silhueta, wordmark e ícone de janela.
7. **Revisão visual e regressão.** Gerar previews PT/EN, normal/compacto, cinco temas, movimento ligado/desligado e toast de sucesso/erro; revisar legibilidade, cortes, tooltips e logo. Corrigir problemas encontrados e atualizar status das specs.
8. **Validação técnica.** Executar `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked --release` e `cargo build --locked --release --target x86_64-pc-windows-gnu`, mais `git diff --check`.

## Arquivos e fronteiras esperados

- Ajuda e atividade: `src/ui/pages/help.rs`, `src/ui/pages/home.rs` e, se necessário, `src/ui/pages/mod.rs`.
- Tooltips: `src/ui/pages/settings.rs`, `src/ui/pages/experimental.rs`, `src/ui/widgets.rs`; helpers locais novos apenas se a reutilização justificar.
- Glass: `src/ui/widgets.rs`, `src/ui/theme.rs` e painéis customizados de `home.rs`, `help.rs`, `settings.rs`, `nav.rs` e `toasts.rs`.
- Movimento/marca: `src/ui/background.rs`, `src/ui/theme.rs`, `src/ui/nav.rs`, `src/app.rs`, `src/main.rs` e/ou `assets/icon.png` somente se necessário para o mascaramento do E.
- Toast: `src/app.rs`, `src/ui/toasts.rs`.
- Especificações: cinco arquivos `SPEC-*-v1.2.0.md` e mapa aprovado; marcar implementado depois da validação.

Preservar os limites por módulo; não alterar servidor, protocolo, métricas de rede, persistência/defaults nem adicionar dependência sem reabrir a decisão de escopo.

## Riscos e mitigação

- **Backdrop blur não disponível no renderer:** verificar antes de implementar; usar vidro translúcido sem blur real, conforme aprovação, em vez de shader/custom renderer pesado.
- **Legibilidade em Frost/cores customizadas:** validar contraste de cartões e widgets nos cinco temas; manter camadas de foreground opacas.
- **Custo de animação:** limitar formas e frequências; medir visualmente e preservar o caminho estático em movimento reduzido.
- **Logo raster com áreas semelhantes:** fazer máscara determinística apenas para as regiões de destaque; comparar alpha/silhueta e vários temas antes de aceitar o asset.
- **Cobertura grande de strings:** limitar a revisão a texto visível da UI Rust e mudanças necessárias para coerência; não reescrever documentação ou mensagens de protocolo.

## Aprovações e publicação

As especificações e este plano foram aprovados pelo usuário em 2026-12-22. Implementar e testar localmente. Não criar commit, push, tag nem publicar `v1.2.0` sem uma autorização explícita posterior.
