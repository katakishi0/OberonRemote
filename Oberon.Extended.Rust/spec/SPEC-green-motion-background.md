# Spec Delta: Green Motion Background — v1.1.0

**Status:** aprovada e implementada para `v1.1.0`
**Module id:** `green-motion-background`
**Base:** `Oberon.Extended.Rust/src/ui/background.rs`

## Objetivo

Tornar o fundo verde animado do Oberon Extended mais perceptível, mantendo a interface legível e fluida. O app já desenha brilhos radiais lentos e oferece a preferência persistente “Reduzir movimento”.

## Novo comportamento

- Na identidade Xbox Green, o brilho verde de fundo fica visivelmente mais presente e continua com movimento suave.
- A animação não reduz a legibilidade do texto nem o contraste dos cartões e controles.
- Quando “Reduzir movimento” estiver ligado, o fundo permanece estático, sem pulsação ou deriva.
- As demais identidades visuais mantêm suas cores próprias; não há animação que bloqueie a interface.

## Critérios de sucesso

1. Capturas `--demo` da tela principal em 1280×820 e 1040×640 mostram o realce verde proeminente, mantendo os cartões e o texto legíveis.
2. Com movimento reduzido, capturas em instantes separados mostram o fundo estático.
3. O efeito usa o painter existente, sem nova dependência e sem aumentar perceptivelmente o custo de renderização.
4. `cargo fmt`, Clippy estrito, 20 testes, previews e builds release Windows/Linux passam.

## Limites

- Alterar apenas o fundo animado; não redesenhar páginas, controles, temas não verdes ou a navegação.
- Não adicionar configurações novas: reutilizar `reduce_motion`.
