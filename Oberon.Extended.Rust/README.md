# Oberon Remote Extended — Rust edition

Reescrita completa do Oberon Remote Extended em Rust (eframe/egui). O app continua falando
o mesmo protocolo WebSocket (porta **26401**) com o app **Oberon Remote Input** do Xbox,
então você pode usar esta versão no lugar da versão C# sem mudar nada no Xbox.

![Controles](docs/screenshots/controllers.png)

## O que mudou

- **UI nova**, com sidebar animada, transições entre páginas, toasts, chips, barras
  segmentadas, medidores animados e temas (Xbox, Midnight, Obsidian, Ember, Frost).
- **Controles realistas digitais**: corpo vetorial, analógicos que se movem, gatilhos com
  curso, botões que **brilham** ao serem apertados, touchpad com lightbar no DualSense,
  A/B/X/Y coloridos e logo do Xbox / home do Switch.
  - Xbox: D-pad em disco, X logo verde no botão Guide.
  - DualSense: × ○ □ △, touchpad, botões create/options/mute, D-pad de 4 botões.
  - Switch Pro: A/B/X/Y coloridos (disposição Nintendo).
- **Teste de vibração** por controle, com três padrões: Curto (0,6 s a 70 %),
  Longo (1,6 s a 100 %) e Pulsos (3 × 0,25 s). Funciona pelo gilrs (ff) e pelo XInput.
- **Rumble do jogo**: os 16 bytes de vibração que o Xbox envia em cada request são
  repassados ao controle local. No menu Controles há um medidor "Vibração do jogo" (motores
  L/R) e o pad na tela treme junto. A vibração para sozinha se o jogo pausar ou se o Xbox
  parar de perguntar (mais de 1 s sem request).
- **Servidor** com estatísticas (requests/s, latência), pausa com pacote neutro, escolha de
  endereço de bind e log ao vivo.
- **Experimental**: controle virtual por teclado/mouse, mapeamento de teclas e turbo.
- Interface em **português e inglês**, arquivo de settings portátil.

| Início | Configurações |
| --- | --- |
| ![Início](docs/screenshots/home.png) | ![Configurações](docs/screenshots/settings.png) |

## Como usar

1. Baixe o instalador (`Oberon_Extended_Rust_Setup_Windows_x64.exe`) ou o ZIP portátil nos
   artefatos do GitHub Actions / releases.
2. Abra o app, escolha o IP da sua rede local (o mesmo em que o Xbox está) e clique em
   **Iniciar servidor**.
3. No Xbox, abra o **Oberon Remote Input** e conecte ao nome do PC mostrado na tela.

### Linha de comando

```
oberon-extended [--demo] [--page <home|controllers|experimental|settings|logs|help|about>]
                [--lang pt|en] [--theme <xbox|midnight|obsidian|ember|frost>]
                [--preview <arquivo.png>] [--delay <s>] [--size <LxA>]
```

`--preview` renderiza a janela e salva um PNG sem interação (usado pelos testes do CI).
`OBERON_GRID=1` desenha uma grade de coordenadas sobre o controle (ajuda de layout).

## Compilar

```bash
cd Oberon.Extended.Rust
cargo build --release          # binário: target/release/oberon-extended
cargo test                     # testes de unidade + protocolo (servidor real em 127.0.0.1)
```

No Windows, o binário já sai com ícone e manifesto de DPI (via `winresource`). No CI ele é
renomeado para `Oberon.Extended.exe` para ficar igual à versão C#.

O workflow [`.github/workflows/oberon-extended-rust.yml`](../.github/workflows/oberon-extended-rust.yml)
roda em `windows-latest` e `ubuntu-latest`: fmt, clippy (`-D warnings`), testes, build
release, smoke test, ZIP portátil, instalador Inno Setup e, em tags `v*`, anexa os
artefatos à release.

## Protocolo

| Mensagem | Direção | Conteúdo |
| --- | --- | --- |
| Handshake | PC → Xbox | `[0x0A] + hostname` |
| Request | Xbox → PC | `[0xFA]` ou `[0xFA] + 16 bytes de rumble` (L, R, LT, RT, ...) |
| Resposta | PC → Xbox | 100 bytes: 4 slots × 25 bytes (`0xFF`, LX, LY, RX, RY, LT, RT, botões, dpad) |

## Créditos e licença

Projeto original: Oberon Remote, de SamsidParty. O fork Oberon Remote Extended é do
katakishi0. Esta versão Rust mantém a mesma licença (MS-RL). Veja [LICENSE](../LICENSE).
