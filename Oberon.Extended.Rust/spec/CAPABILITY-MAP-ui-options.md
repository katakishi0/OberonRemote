# Mapa de capacidades — personalização de fundo e operação simples

| Módulo | Responsabilidade | Dependências |
|---|---|---|
| `background-styles` | Estilos selecionáveis e persistidos, incluindo ondas inspiradas no PS3 XMB, animações Orbit/Partículas, visual ambiente atual e opção estática; seletor e mini preview em Configurações. | — |
| `home-advanced-disclosure` | Home para iniciantes com IP copiável e status em linguagem simples; controles técnicos em seção recolhível “Avançado”, sem alterar o ciclo de vida do servidor. | — |
| `minimize-on-close` | Preferência nas Configurações que converte o pedido de fechar em minimizar da janela; servidor permanece ativo enquanto o app estiver minimizado. | — |
| `preview-harness` | Opções do modo preview para escolher fundo e abrir a seção avançada, para screenshots reprodutíveis. | `background-styles`, `home-advanced-disclosure` |

Ordem de implementação: `background-styles` → `preview-harness`; `home-advanced-disclosure` e `minimize-on-close` podem ser implementados em paralelo depois da extensão de Settings.