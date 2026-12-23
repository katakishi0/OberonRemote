# Spec Delta: Paleta de comandos rápidos

**Status:** implementada; busca e seleção têm testes unitários. Smoke de teclado em janela real ainda não confirmado.

## Objetivo

Dar acesso rápido por teclado às ações frequentes sem obrigar o usuário a procurar controles entre páginas.

## Comportamento novo

- `Ctrl+K` (ou `Cmd+K` em macOS) abre/fecha uma paleta pesquisável com foco imediato no campo de busca.
- Resultados incluem navegação para páginas principais, iniciar/parar servidor conforme o estado e copiar o endereço de conexão.
- Setas navegam resultados; `Enter` executa; `Esc` fecha e restaura o foco anterior.
- A paleta apresenta atalhos e estados, evita executar ações indisponíveis e usa a mesma linguagem de interface PT/EN.
- A animação respeita `reduce_motion`; todas as operações continuam acessíveis por mouse e teclado.

## Critérios de sucesso

1. Abrir, pesquisar, executar, fechar e restaurar foco funcionam sem mouse.
2. Busca sem correspondência informa claramente que não há resultados.
3. Ações refletidas na interface usam caminhos já existentes e não duplicam lógica de rede/servidor.
4. `cargo fmt --all -- --check`, `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings` e preview são aprovados.

## Limites

- Sem dependências novas e sem atalhos globais do sistema operacional.
- Atalhos não interceptam digitação em campos de texto, rebinding de teclas ou diálogos modais.
- Não mudar o protocolo Xbox nem o comportamento de conexão existente.
- O trabalho não inclui bump de versão, push ou release.

## Implementação e verificação

- Implementada a abertura/fechamento por `Ctrl/Cmd+K`, pesquisa, navegação por setas, execução por Enter, fechamento por Escape, ações para páginas/servidor/endereço, foco e strings PT/EN.
- Filtros (sem distinção de maiúsculas e com palavras-chave), consulta vazia/sem resultados e seleção circular têm cobertura unitária.
- Preview determinístico `--preview-palette` foi renderizado e revisado; compilação e Clippy passaram.
- Limitação: tentativa de smoke sintético de teclado via Xvfb não foi conclusiva porque o servidor X sem window manager não entregou os eventos. Não registrar isso como teste de teclado aprovado.
