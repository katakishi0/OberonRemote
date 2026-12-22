# Spec Delta: Explicações nas configurações — v1.2.0

**Status:** Implementada localmente; validação concluída em 2026-12-22
**Module id:** `settings-explainers`

## Objetivo

Ajudar quem não conhece os termos técnicos a entender as opções antes de alterá-las.

## Comportamento atual

Algumas linhas têm descrições gerais, mas não há ajuda contextual uniforme junto a sliders e opções técnicas. Os conceitos de zona morta e taxa de captura, por exemplo, podem ser pouco claros.

## Novo comportamento

- Mostrar um pequeno affordance de informação (`i`) ao lado do nome de configurações que precisam de explicação.
- Ao passar o mouse ou focar o controle de informação pelo teclado, mostrar uma explicação curta, clara e disponível em PT-BR e EN.
- Prioridade de cobertura: zona morta, sensibilidade, taxa de captura (Hz), inverter e trocar eixos/botões, vibração, captura Xbox em segundo plano, turbo, porta, interface de escuta e inicialização automática.
- Textos explicam o efeito e implicações sem exigir conhecimento de termos como “deadzone” ou “polling”.

## Critérios de sucesso

1. Cada opção da lista de prioridade tem tooltip curto nos dois idiomas.
2. Ícones de informação ficam visualmente próximos do respectivo rótulo, sem empurrar o controle ou quebrar a linha.
3. Os textos são acessíveis por teclado; não dependem só de cor e mantêm contraste.
4. Não há alteração no valor padrão ou efeito operacional das opções; fmt, Clippy, testes e previews passam.

## Validação

As dicas PT/EN foram adicionadas às opções previstas. O helper de informação usa uma resposta clicável/focável; o texto aparece em hover e também quando o widget recebe foco de teclado, e fica associado à descrição de acessibilidade. A revisão visual confirmou posição e contraste dos marcadores. Defaults e lógica dos controles não mudaram; os testes e builds passaram.

## Limites

- Não criar novas configurações ou alterar defaults.
- Não substituir a página de ajuda ou descrições que já esclarecem adequadamente uma opção.
- Evitar parágrafos longos em tooltips; detalhes adicionais ficam na Ajuda apenas se necessário.
