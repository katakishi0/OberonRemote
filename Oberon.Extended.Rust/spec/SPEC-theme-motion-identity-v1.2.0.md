# Spec Delta: Movimento de fundo e identidade temática — v1.2.0

**Status:** Implementada localmente; validação concluída em 2026-12-22
**Module id:** `theme-motion-identity`

## Objetivo

Enriquecer o fundo com variações suaves de formas luminosas animadas e fazer o E do logotipo acompanhar o tema selecionado.

## Comportamento atual

O fundo desenha dois brilhos radiais com movimento lento; o asset de logo é carregado como imagem estática com cor de destaque fixa. A preferência `reduce_motion` já existe.

## Novo comportamento

- Acrescentar variações discretas de formas/orbes/ribbons luminosos, sincronizadas com a paleta do tema; movimento decorativo, lento e não intrusivo.
- O E/marca gráfica do Oberon recebe a cor de destaque do tema atual, inclusive quando a identidade visual muda; preservar forma, proporção e legibilidade do logotipo.
- A animação respeita `Reduzir movimento`: brilho e formas ficam estáticos quando a opção está ligada, sem deslocamento, rotação ou pulsação.
- O efeito não pode competir com texto ou cartões e não pode bloquear interação.

## Critérios de sucesso

1. Previews dos cinco temas apresentam animação ambiente coerente com cada paleta e sem degradação perceptível de contraste.
2. A marca E acompanha o tema e a cor de destaque selecionados, sem recolorir indevidamente o nome/texto do logotipo.
3. Duas capturas em tempos diferentes com movimento reduzido mantêm as formas e o logo estáticos.
4. Não há dependências novas; custo de renderização permanece compatível com a animação atual; fmt, Clippy, testes e previews passam.

## Validação

Previews dos cinco temas e capturas em dois tempos foram revisados, incluindo o logo e sua máscara de alpha. Na comparação de movimento reduzido, a faixa de fundo sem conteúdo entre x=1260–1278 ficou pixel a pixel igual; as diferenças restantes se localizaram na região dos controles sintéticos do modo demo (x=304–1109, y=349–553) e em 2 pixels de borda do frame, não nas formas luminosas. Isso confirma que o canvas de fundo permanece estático. Não foram adicionadas dependências.

## Limites

- Não transformar o logotipo em uma animação independente nem alterar seu desenho original.
- Não remover ou renomear a preferência persistente de movimento reduzido.
- Não adicionar modo de partículas rápido, flashes ou parallax de alta amplitude.
