# Especificação delta: captura de controles em segundo plano

**Status:** implementada e validada para `v1.1.0`
**Versão-alvo:** `v1.1.0` (aprovada pelo usuário)

## Objetivo

Manter a entrada de um controle Xbox disponível para o app Oberon no console enquanto a janela do Oberon Extended está minimizada ou sem foco. A preferência deve vir ativada por padrão e poder ser desativada pelo usuário.

## Comportamento atual

- A leitura do controle roda em uma thread própria, fora do ciclo de renderização da interface.
- No Windows, o modo automático prefere `gilrs`/Windows Gaming Input quando reconhece um controle e consulta XInput apenas como fallback.
- Não existe uma preferência para escolher o caminho de captura de controles Xbox em segundo plano.

## Novo comportamento

- Adicionar uma opção persistente, habilitada por padrão, chamada **Continue controller input in the background** / **Continuar capturando o controle em segundo plano**.
- Quando ativada no Windows, priorizar a leitura via XInput para controles Xbox reconhecidos pelo XInput. Não criar duas entradas para o mesmo controle.
- Controles não-Xbox continuam sendo lidos pelo backend atual (`gilrs`).
- Quando desativada, manter a seleção automática atual dos backends.
- A opção não pausa nem encerra o servidor quando a janela perde foco ou é minimizada. Fechar o app continua encerrando-o normalmente.
- A preferência antiga ausente no arquivo de configurações deve assumir `true`; a escolha do usuário deve sobreviver a reinicializações.
- Exibir a configuração na interface em português e inglês.
- Adicionar testes para o padrão/migração das configurações e para a seleção de backend sem duplicar um controle Xbox.

## Critérios de aceitação

1. Uma instalação nova inicia com captura em segundo plano ativada.
2. Arquivos de configuração existentes, sem a nova chave, continuam válidos e carregam o padrão ativado.
3. O usuário pode desativar e reativar a opção; a preferência permanece após reiniciar o app.
4. Com a opção ativa, um controle Xbox visível em XInput produz uma única entrada e continua sendo consultado mesmo sem foco da janela.
5. Desativar a opção restaura o modo automático atual; controles não-Xbox continuam funcionando pelo backend existente.
6. `cargo fmt`, 20 testes, Clippy estrito e builds release Linux e Windows x64 GNU passam; o workflow de publicação será validado após o push da tag.
7. A release `v1.1.0` inclui notas de alteração descrevendo a preferência e os controles afetados.
8. O caminho gilrs distingue os botões LB/RB dos gatilhos analógicos LT/RT, sem mapear `Trigger2` nos bits de LB/RB.

## Limites

- Não adicionar ícone de bandeja, inicialização com o Windows ou opção de fechar para a bandeja.
- Não alterar protocolo de rede, rumble, servidor ou comportamento de encerramento.
- Corrigir o mapeamento existente do gilrs que confundia `Trigger2` com LB/RB; essa correção foi identificada no teste de aceitação.
- A opção direciona o backend XInput para controles Xbox no Windows; no Linux, a captura em segundo plano continua pelo backend existente.

## Decisão aprovada

A opção prioriza XInput para controles Xbox no Windows quando ativada, evita uma segunda entrada gilrs para o mesmo controle, preserva gilrs para os demais controles e respeita o modo manual “gilrs only”. Com a opção desligada, o modo Auto retorna à seleção anterior.
