# Spec Delta: README do projeto

**Status:** implementado e revisado localmente; sem release nesta iteração.

## Objetivo

Apresentar o projeto com clareza a quem chega pelo GitHub, explicando a edição Rust, a relação com o app original de Xbox e como instalar, conectar, compilar e contribuir.

## Conteúdo esperado

- Hero limpo em inglês com indicação clara de que Rust é a edição principal e link para releases.
- Explicação simples do fluxo PC → WebSocket na rede local → Oberon Remote Input no Xbox.
- Seção “Why Rust?” explicando builds nativos, desempenho previsível, segurança de memória e manutenção multiplataforma sem alegar superioridade absoluta.
- Recursos atuais confirmados no código: controles suportados, captura em segundo plano, feedback visual, rumble, temas/transparência, logs e paleta de comandos quando implementada.
- Instruções Windows/Linux, requisitos Linux, passos para conexão, troubleshooting, build/test, CI, créditos e licença.
- Screenshots existentes e tabelas compatíveis com GitHub; não divulgar disponibilidade de plataforma que não tenha build correspondente.

## Critérios de sucesso

1. README permanece em inglês, correto em relação ao código e sem promessas de recursos não implementados.
2. Links internos e âncoras apontam para arquivos existentes.
3. Créditos, licença, fork original, downloads e instruções de build são preservados e melhor apresentados.
4. Preview textual/links verificados localmente; markdown sem placeholders.

## Limites

- Não alterar licença, créditos, versão do produto, workflow ou texto da página de release.
- Não gerar badge/estatística que induza o leitor a status falsamente verificado.
- Não publicar uma nova release como parte desta iniciativa.
