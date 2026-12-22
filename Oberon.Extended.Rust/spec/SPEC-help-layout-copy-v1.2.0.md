# Spec Delta: Espaçamento e textos da interface — v1.2.0

**Status:** Implementada localmente; validação concluída em 2026-12-22
**Module id:** `help-layout-copy`

## Objetivo

Tornar a Ajuda fácil de ler, corrigir rótulos visualmente comprimidos na atividade do Xbox e revisar textos visíveis em português brasileiro e inglês.

## Comportamento atual

- Na Ajuda, o título e a descrição começam a apenas 24 px do centro do ícone, cujo círculo tem raio de 24 px; o texto praticamente toca a bolinha.
- Na atividade do painel Xbox, o rótulo `ATIVIDADE` fica muito próximo da linha de métricas acima.
- A tela publicada não contém uma métrica de pacotes perdidos; a spec não adiciona diagnóstico nem inventa esses dados.
- Há textos em português que podem soar pouco naturais, como a preposição usada para se referir ao Xbox.

## Novo comportamento

- Separação visual consistente entre o círculo/ícone, o título e a descrição de cada etapa de Ajuda.
- Respiro vertical perceptível entre as métricas e o título do gráfico de atividade; rótulos não se tocam nem se sobrepõem.
- Revisão do texto visível em PT-BR e EN nas páginas atuais, sem alterar o significado funcional ou adicionar métricas.
- O texto continua legível em largura/altura menores e não fica cortado.

## Critérios de sucesso

1. Preview de Ajuda em PT e EN mostra pelo menos 12 px de espaço visual entre o círculo do ícone e o início do texto.
2. No preview da Início, `ATIVIDADE` e rótulos de métricas têm separação vertical clara, sem colisão em tamanho padrão e compacto.
3. Uma revisão por busca dos rótulos PT/EN do app elimina erros de gramática, espaçamento e termos inconsistentes identificados no escopo; não acrescenta indicador de perda de pacotes.
4. `cargo fmt`, Clippy, testes e previews offscreen continuam passando.

## Validação

Previews PT/EN e em 1280×820 e 1040×540 revisados; afastamento dos ícones na Ajuda e espaçamento da atividade ajustados. A auditoria de copy corrigiu, entre outros, “Xbox conectado”, “no Xbox”, “no Início” e “LINK DO XBOX”. Busca direcionada não encontrou as formas gramaticais problemáticas; protocolo e métricas permanecem inalterados.

## Limites

- Não alterar protocolo, cálculo de métricas, telemetria ou comportamento da rede.
- Não redesenhar os ícones nem trocar a hierarquia de navegação.
