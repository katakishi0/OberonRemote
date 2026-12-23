# Spec Delta: Refinamento de animações

**Status:** implementado e validado localmente; sem publicação nesta iteração.

## Objetivo

Dar mais fluidez e personalidade ao Oberon Extended sem tornar a interface cansativa, reduzir a legibilidade ou prejudicar controles de baixo desempenho.

## Comportamento novo

- Transições de página com entrada/saída suave e curta, respeitando `reduce_motion` (instantânea quando ativado).
- Elementos de destaque recebem microinterações consistentes: hover lift discreto, feedback de clique e feedback de conexão/atividade sem flashes agressivos.
- Toasts e command palette (módulo dependente) usam curvas de easing coerentes e são interrompíveis sem saltos.
- A animação decorativa do fundo mantém o modo e a configuração existentes; reduzir movimento remove movimento decorativo.

## Critérios de sucesso

1. Navegar entre páginas não causa flicker, sobreposição persistente ou perda de foco.
2. `reduce_motion=true` desativa animações decorativas e reduz transições, mas mantém feedback não animado.
3. Movimento contínuo não cria busy loop; permanece limitado pela cadência atual de repaint.
4. As alterações passam por `cargo fmt --all -- --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings` e preview sob Xvfb.

## Limites

- Sem dependências novas, shaders, partículas de alta densidade ou animação que obscureça dados de input.
- Não alterar protocolo, polling, latência do input nem opção de transparência já entregue.
- O trabalho não inclui bump de versão, push ou release.

## Implementação e verificação

- Refinadas a transição de páginas, o destaque/hover da navegação, a entrada e saída de toasts, o modal e a abertura/fechamento da paleta, preservando `reduce_motion`.
- Capturas de Home (PT/Xbox) e paleta (EN/Midnight) revisadas em 1280×820; previews de movimento normal/reduzido e temas também foram inspecionados.
- `cargo fmt --all -- --check`, Clippy estrito, 16 testes unitários, 8 testes de integração e builds release Linux ARM64 e Windows x64 GNU passaram.
- Limitação: não foi possível concluir smoke de interação por teclado em Xvfb sem window manager; o preview visual determinístico passou.
