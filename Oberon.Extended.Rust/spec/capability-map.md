# Capability Map: Oberon Extended v1.1.0

**Status:** all three selected modules implemented and validated for release.

| Module id | Responsibility | Depends on |
|---|---|---|
| `controller-input` | Captura Xbox persistente em segundo plano e correção do mapeamento LT/RT versus LB/RB | — |
| `sidebar-layout` | Separar seletor PT/EN e versão do cartão de estado/uptime, sem sobreposição em alturas menores | — |
| `green-motion-background` | Reforçar o brilho verde animado do fundo, respeitando a preferência de movimento reduzido | — |

Build order: concluir `controller-input`; depois `sidebar-layout` e `green-motion-background` (independentes).

Fora do escopo desta versão: opções de diagnóstico ou ajuste de rede/perda de pacotes.
