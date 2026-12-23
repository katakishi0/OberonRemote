# Spec Delta: Personalização visual e transparência — v1.2.1

**Status:** implementação local concluída; validação automatizada aprovada  
**Motivação:** a alternativa translúcida da v1.2.0 usava alpha excessivamente alto (cartões ~93%, toast ~91%) e não oferecia controle para o usuário.

## Objetivo

Tornar visível o efeito translúcido, permitir ajuste do nível de transparência para cartões e notificações, e expor esses controles em uma seção facilmente identificável de Personalização Visual nas Configurações.

## Comportamento novo

- Uma seção `Personalização visual` / `Visual customization` expõe dois sliders, com percentual legível: transparência dos cartões e transparência das notificações.
- Cartões padrão usam 45% de transparência; notificações padrão, 55%. O usuário pode ajustar cada um em uma faixa segura de 20% a 70%.
- A mudança é pré-visualizada ao vivo, incluindo o toast de servidor iniciado, e persiste após reiniciar.
- Configurações existentes sem esses campos continuam carregando normalmente pelos defaults do serde; restaurar padrões volta aos valores definidos acima.
- A camada visual mantém texto, ícones, ilustrações e controles nítidos. Sem suporte confiável a backdrop blur no renderer egui atual, declarar e usar tratamento translúcido/tintado, sem simular blur verdadeiro nem adicionar dependência de shader.

## Validação local

- `cargo fmt --all`, `cargo test` (21 testes no total), `cargo clippy --all-targets -- -D warnings`, `cargo build --release` e `cargo check --target x86_64-pc-windows-gnu`: aprovados.
- `git diff --check`: aprovado.
- Preview em execução foi gerado nos cinco temas via modo de captura do app/Xvfb, incluindo toast “Servidor iniciado”; também foram renderizados previews com os dois controles nos extremos de 20% e 70% usando configuração temporária.
- A revisão identificou sobreposição entre o rótulo longo das notificações e o ícone de ajuda; o espaço máximo dos sliders foi ampliado e as capturas foram regeradas. O rótulo e o ícone estão separados nos previews revisados.
- A translucidez fica perceptível em temas escuros e Frost; com 70% o fundo aparece bastante e reduz naturalmente o contraste percebido em alguns painéis, por isso o limite de ajuste permanece em 70%.
- Folha de contato: `previews-visual-customization-v1.2.1.png` (cinco temas). Capturas dos extremos ficam em `/tmp/oberon-previews/settings-range-0.20.png` e `settings-range-0.70.png` no ambiente desta sessão.
- A versão do pacote permanece 1.2.0 no checkout, sem commit, push ou publicação desta alteração.

## Critérios de sucesso

1. É possível achar os controles em Configurações > Personalização visual; labels são PT-BR/EN, keyboard-operáveis e mostram percentual.
2. O fundo fica claramente perceptível atrás dos cartões e dos toasts nos temas escuros e claros, sem prejudicar leitura/interação.
3. Iniciar servidor mostra um toast visivelmente translúcido e o slider de toast o altera ao vivo.
4. Preferências antigas, defaults de controle, protocolo e comportamento de rede permanecem intactos; defaults de transparência são validados por teste.
5. `cargo fmt`, Clippy, testes, builds Linux/Windows e previews passam; validação visual feita nos cinco temas e nos extremos do intervalo.

## Limites

- Não alterar a tag ou o conteúdo publicado `v1.2.0`; este trabalho incrementa para `v1.2.1`.
- Não afirmar que há blur real; a técnica implementada deve ser descrita como translucidez/vidro estilizado.
- Esta implementação local não implica publicar uma nova release sem pedido explícito específico.
