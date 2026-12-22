# Spec Delta: Superfícies de vidro fosco — v1.2.0

**Status:** Implementada localmente; validação concluída em 2026-12-22
**Module id:** `glass-surfaces`

## Objetivo

Dar às caixas/cartões da interface uma aparência mais integrada ao fundo animado, com translucidez e profundidade, mantendo conteúdo e controles nítidos.

## Comportamento atual

Os cartões usam preenchimentos quase opacos via `widgets::card`; cartões desenhados manualmente também usam cores sólidas. O fundo animado não aparece através dessas superfícies.

## Novo comportamento

- Aplicar um tratamento coerente de vidro fosco/translúcido a cartões e painéis principais, incluindo slots de controle, Comece aqui, Registro, Ajuda, Configurações e Link da Xbox.
- Texto, ícones, imagens de controles e widgets permanecem nítidos, com contraste suficiente nos cinco temas e em cores de destaque personalizadas.
- Usar blur real do conteúdo que está atrás do cartão apenas se o renderer egui permitir de forma confiável e com custo aceitável; caso contrário, usar uma aproximação leve de vidro (alpha, gradiente/tinta temática, borda e sombra suave), sem nova dependência.
- Controles interativos não podem ficar transparentes a ponto de perder seus estados de foco, hover ou limite.

## Critérios de sucesso

1. Screenshots das páginas Início, Ajuda e Configurações mostram cartões visualmente translúcidos com o fundo percebido suavemente por trás, e conteúdo foreground nítido.
2. Texto pequeno e controles mantêm legibilidade nos temas Xbox Green, Midnight, Obsidian, Ember e Frost.
3. Sem flicker, perda de camadas ou aumento perceptível de custo; sem dependências novas.
4. `cargo fmt`, Clippy, testes e previews offscreen continuam passando.

## Validação

O renderer egui/eframe não recebeu backdrop blur: foi usada a alternativa translúcida previamente prevista, com alpha, borda e sombra, sem dependências novas. As páginas Início, Ajuda e Configurações foram revisadas nos cinco temas; conteúdo e ilustrações permanecem nítidos. Clippy, testes e builds release passaram.

## Limites

- Nunca aplicar blur aos textos, ícones, imagens de controle ou inputs.
- Não modificar o desenho funcional ou a disposição interna dos cartões, salvo o necessário para preservar contraste.
- Não substituir o fundo animado nem remover a opção de movimento reduzido.
