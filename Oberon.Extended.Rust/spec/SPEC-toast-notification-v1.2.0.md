# Spec Delta: Notificação do servidor — v1.2.0

**Status:** Implementada localmente; validação concluída em 2026-12-22
**Module id:** `toast-notification`

## Objetivo

Reduzir o excesso visual na notificação de início do servidor e deixar inequívoco o estado sem competir com o conteúdo principal.

## Comportamento atual

O toast de início exibe `Servidor iniciado` e o endereço inteiro com prefixo `ws://`; tem uma barra vertical verde à esquerda e uma barra horizontal de tempo restante na borda inferior.

## Novo comportamento

- Mensagem principal curta, por exemplo “Servidor ativo”, com estado e endereço apresentado em formato simples apenas se ele for útil para a ação imediata.
- Remover o prefixo técnico `ws://` da notificação de sucesso; o endereço copiável e completo permanece na página Início.
- Simplificar os acentos verdes (barra lateral e progresso inferior) para um único indicador discreto de duração, sem parecer caracteres ou decoração solta.
- Preservar cores e ícones de sucesso, informação, aviso e erro, pausa do tempo ao passar o mouse e fechamento por clique.
- Manter animação de entrada/saída suave e respeitar movimento reduzido.
- Posicionar o toast compacto no centro superior, sem cobrir os indicadores de estado da faixa superior.

## Critérios de sucesso

1. Preview mostra título e corpo legíveis sem `ws://`, sem elementos verdes que pareçam texto ou símbolos perdidos.
2. Erros ainda exibem mensagem explicativa; cópia do endereço na página Início permanece inalterada.
3. Toast continua fechável e o timer pausa em hover; animação reduz-se quando `reduce_motion` está ativo.
4. fmt, Clippy, testes e previews offscreen passam.

## Validação

A captura real do app em 1280×820 confirma o toast de sucesso compacto, sem endereço técnico e sem sobreposição aos três indicadores do cabeçalho. O corpo compacto usa 48 px; notificações com mensagem explicativa preservam altura maior. A lógica de servidor, o endereço copiável e as ações existentes permanecem inalterados.

## Limites

- Não alterar a lógica do servidor, o protocolo ou as informações da página Início.
- Não esconder erros nem retirar as ações de interação existentes.
