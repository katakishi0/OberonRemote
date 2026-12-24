# Spec Delta: personalização do fundo, Home simplificada e janela minimizável

**Status:** solicitado pelo usuário; implementar e gerar previews locais para revisão. Sem push, tag ou release nesta tarefa.

## Objetivo

Dar ao usuário mais controle sobre a aparência do Oberon Extended, deixar a conexão mais fácil para iniciantes e oferecer uma opção explícita para minimizar em vez de fechar a janela.

## Decisões de escopo

- Preservar o estilo de fundo atual como padrão para não surpreender quem atualizar.
- Oferecer estilos distintos, incluindo **XMB inspirado no PS3**, órbitas, partículas/ambiente e um modo estático. XMB é uma homenagem visual independente, não uma interface ou asset oficial da Sony.
- Na Home, manter o IP de conexão e uma indicação simples de prontidão sempre visíveis. Recolher porta, interface de escuta, status técnico e controles secundários dentro de “Avançado”, fechado por padrão.
- Expandir/recolher “Avançado” só altera o que é mostrado. Não pode iniciar, parar, pausar nem reconfigurar o servidor. Preservar `autostart_server` e seu default atual (`true`).
- “Minimizar ao fechar” fica em Configurações, opcional e desativado por padrão. Quando ligado, intercepta o pedido de fechar, minimiza a janela normal do sistema e mantém o processo/servidor ativos; não promete ícone na bandeja. Quando desligado, o fechamento atual permanece.
- Sem dependências novas, mudanças no protocolo ou publicação desta iteração.

## Implementação

- Persistir estilo do fundo e `minimize_on_close` em `Settings`, com defaults e desserialização retrocompatíveis.
- Selecionar o estilo em Personalização visual, mostrar mini preview e manter comportamento de movimento reduzido (sem movimento em nenhum estilo).
- Despachar o renderizador por estilo usando tema/acento atuais, desenho leve e tempo de animação já existente.
- Manter na Home um endereço local grande e copiável, explicar em linguagem leiga como usá-lo no Xbox e mover campos/controles técnicos para uma divulgação acessível PT/EN com seta e rótulo “Avançado”/“Advanced”.
- Interceptar o evento de fechar da janela com o comando suportado pelo `eframe`/`egui`, emitindo cancelamento do fechamento e minimização somente quando a preferência estiver ativa.
- Estender o preview CLI para escolher estilo e estado da seção avançada; produzir capturas Home básico, Home avançado e Configurações/XMB.

## Critérios de sucesso

1. Preferências novas são salvas/carregadas e configurações JSON antigas continuam válidas; defaults preservam o fundo atual e fechamento normal.
2. Pelo menos quatro estilos perceptivelmente diferentes estão disponíveis, incluindo XMB. `reduce_motion` congela todos e a opção estática nunca anima.
3. Home mostra IP e ação/estado simples sem porta e configurações técnicas no modo recolhido; “Avançado” revela esses detalhes, e expandi-lo/recolhê-lo nunca muda `is_running()`.
4. Ativando “Minimizar ao fechar”, o evento de fechamento minimiza a janela sem chamar o shutdown do processo; desativado, fecha normalmente.
5. Interfaces novas têm textos PT-BR/EN, rótulos acessíveis e operabilidade por mouse/teclado.
6. `cargo fmt --all -- --check`, Clippy estrito e testes passam; builds release Linux/Windows e previews de Home/Settings são verificados quando disponíveis.

## Fora de escopo

- Implementar bandeja do sistema, restaurar a janela por ícone de tray ou adicionar um verdadeiro XMB de navegação para o aplicativo inteiro.
- Alterar o default de inicialização do servidor, o protocolo Xbox, ports padrão, input de controle, tema global ou identidade oficial.
- Commit, push, nova versão, tag ou release.