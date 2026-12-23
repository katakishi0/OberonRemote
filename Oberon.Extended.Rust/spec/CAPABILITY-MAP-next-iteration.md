# Capability Map: Oberon Extended — próxima iteração

## Objetivo

Dar ao app Rust uma sensação mais viva e refinada, acrescentar uma forma rápida de operar as tarefas comuns e apresentar o projeto com mais clareza no README em inglês.

| Module id | Responsabilidade | Depende de | Status |
|---|---|---|---|
| `motion-polish` | Refinar transições entre páginas, entrada de conteúdo e feedback de interação; obedecer a opção Reduzir movimento e manter baixo custo de renderização. | — | Implementado; testes e builds passaram; previews visuais revisados. |
| `quick-command-palette` | Adicionar paleta de comandos pesquisável por `Ctrl+K`, com navegação de páginas, iniciar/parar servidor e copiar endereço; exibir atalhos disponíveis e suportar teclado. | `motion-polish` para transições de abertura/fechamento consistentes | Implementada; busca/seleção testadas; smoke de teclado em janela real pendente. |
| `project-readme` | Reorganizar o README em inglês com identidade visual em Markdown, explicação do protocolo e da arquitetura, benefícios e trade-offs da escolha Rust, instruções de instalação/build, compatibilidade e screenshots atuais. | — | Implementado; imagem da paleta adicionada e links locais verificados. |

## Ordem sugerida

1. `motion-polish` — consolidar transições e feedback visual, preservando `reduce_motion`.
2. `quick-command-palette` — implementar busca/ações, atalhos e foco acessível usando somente dependências existentes.
3. `project-readme` — documentar os recursos entregues, a relação com o app original de Xbox e por que Rust é a edição principal.

## Limites propostos

- Não mudar protocolo de rede, firmware/app do Xbox, suporte a controles ou versões/tag nesta iteração.
- Não adicionar dependências nem reconfigurar o workflow CI.
- A animação deve respeitar movimento reduzido, foco por teclado e legibilidade.
- Atualizar o README em inglês, preservando os créditos, atribuições e licença do projeto original.
- Esta iniciativa não inclui commit, push ou release até solicitação do usuário.
