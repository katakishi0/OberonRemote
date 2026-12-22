# Spec Delta: Sidebar Layout — v1.1.0

**Status:** aprovada e implementada para `v1.1.0`
**Module id:** `sidebar-layout`
**Base:** `Oberon.Extended.Rust/src/ui/nav.rs`

## Objetivo

Corrigir a barra lateral em que o seletor PT/EN e o texto da versão invadem a linha de uptime do cartão do servidor. O código atual posiciona a linha do uptime em `bottom - 46 px` e o seletor/versão na mesma faixa vertical.

## Novo comportamento

- O cartão do servidor continua mostrando estado, porta e uptime sem ser encoberto.
- PT/EN e versão ocupam uma faixa própria, sem sobreposição com o cartão.
- A composição se mantém legível em alturas de janela menores, sem controles inacessíveis ou texto cortado.
- O idioma e a versão continuam visíveis e funcionais.

## Critérios de sucesso

1. Em captura de tela da janela normal e reduzida, PT/EN, versão, estado e uptime não se sobrepõem.
2. Alternar PT/EN continua funcionando e a versão continua correspondente ao binário.
3. `cargo fmt`, Clippy estrito, 20 testes, preview em 1280×820 e 1040×640 e build release Windows/Linux passam.

## Limites

- Alterar somente a composição da barra lateral; não mudar o conteúdo funcional do cartão, navegação ou persistência do idioma.
- Sem dependências novas e sem reestruturação visual de outras páginas.
