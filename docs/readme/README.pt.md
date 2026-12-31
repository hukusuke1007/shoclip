<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">A ferramenta de captura para agentes de IA</p>

<p align="center"><a href="https://shoclip.pages.dev/pt/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#instalação"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#instalação"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#conecte-seu-agente"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#conecte-seu-agente"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#conecte-seu-agente"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#conecte-seu-agente"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#conecte-seu-agente"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  Português
</p>

---

## Capture a tela e entregue ao seu agente

Arraste para capturar uma parte da tela e cole no seu agente de IA. O agente também pode capturar a tela sozinho para conferir o próprio trabalho.

<p align="center"><img src="../images/story.pt.webp" width="840" alt="Um gráfico cujo balão sai cortado na borda direita é gravado, o vídeo é arrastado para um agente, que corrige o problema e faz uma captura para conferir o próprio trabalho"></p>

O ShoClip é um app gratuito para macOS e Ubuntu que fica na barra de menus, com um comando `shoclip` para o terminal. Não é preciso ter conta, e o ShoClip nunca envia suas capturas para lugar nenhum.

- **[Baixar para Mac](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (chip Apple, macOS 14 ou posterior)
- **[Baixar para Linux](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 ou posterior, x64)

Para arm64 e outras formas de instalar, veja [Instalação](#instalação).

## O que dá para fazer

### Capturou, entregou

<img src="../images/paste.pt.webp" width="552" alt="Uma imagem capturada é colada com ⌘V no campo de texto de um agente">

- Pressione ⇧⌘1 e arraste para capturar uma imagem, ou ⇧⌘2 e arraste para gravar um vídeo. A gravação começa quando você solta e termina quando clica em Parar.
- Cole com ⌘V no campo de texto do agente ou arraste a captura das garras do caranguejo. O arquivo também fica na Mesa, ou na pasta que você escolher.
- Se o seu agente não consegue ver vídeos, [conecte-o por MCP](#conecte-seu-agente) e peça “veja o que acabei de capturar”. Ele recebe imagens dos momentos em que a tela mudou.
- Cole a mesma captura no Slack ou em uma pull request do GitHub para mostrar a outras pessoas.

### Seu agente também captura

<img src="../images/ask.pt.webp" width="552" alt="Um agente captura a tela, encontra um botão fora do lugar e corrige">

[Conectado por MCP](#conecte-seu-agente), o agente tira capturas e grava a tela para conferir se o trabalho dele ficou certo. Peça algo como “capture o simulador e confira as margens”. Enquanto ele grava, você vê uma moldura vermelha e um botão Parar, e pode interromper.

### A prova em vídeo

<img src="../images/proof.pt.webp" width="552" alt="Um teste roda no terminal enquanto o ShoClip grava a janela, e o after.mp4 é salvo">

Quando o agente disser “funcionou”, veja com seus próprios olhos. O comando `shoclip` grava enquanto um teste ou outro comando roda, salva um MP4 e termina com o código de saída desse comando.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

No Ubuntu, use `--region 0,0,640,720` no lugar de `--window`.

### Várias ao mesmo tempo

Comece outra gravação ou capture uma imagem enquanto grava. Cada gravação tem seu próprio botão Parar, e as capturas prontas ficam lado a lado. Você também pode mover ou redimensionar a área durante a gravação.

## Conecte seu agente

Em Ajustes > Agentes, escolha seu agente e clique em Executar no Terminal. Ou execute você mesmo o comando correspondente:

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

Para qualquer outro agente, registre `shoclip mcp`, com o caminho completo acima, como servidor stdio.

A captura por agentes vem ativada. Enquanto estiver assim, outros programas do seu computador também podem capturar pelo ShoClip. Você pode desativá-la em Ajustes > Agentes.

## Instalação

### macOS

Você precisa de um Mac com chip Apple e macOS 14 ou posterior. Baixe o [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg), abra-o e arraste o ShoClip para Aplicativos. Na primeira captura, o macOS pede permissão para gravar a tela.

Para usar o comando `shoclip`, crie um link:

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

Você precisa do Ubuntu 26.04 ou posterior com a área de trabalho padrão. Baixe o pacote para [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) ou [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) e instale com o apt. Ele inclui o comando `shoclip`.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### Instalar com um comando

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

Nos dois sistemas, esta linha instala o app e o comando `shoclip`. Execute-a de novo para atualizar.

O ShoClip procura novas versões sozinho. Quando houver uma, você pode atualizar pelo menu dele.

### Compilar a partir do código

Você precisa do [Rust](https://rustup.rs), do [Node.js](https://nodejs.org) 24, do [pnpm](https://pnpm.io) e, no Mac, das ferramentas de linha de comando do Xcode.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## Atalhos

| | Mac | Ubuntu |
| --- | --- | --- |
| Capturar uma imagem | ⇧⌘1 | Ctrl+Shift+1 |
| Gravar um vídeo | ⇧⌘2 | Ctrl+Shift+2 |
| Cancelar a seleção | Esc | Esc |
| Fechar uma captura pronta | Esc | Esc |
| Reproduzir ou pausar um vídeo pronto | Space | Space |
| Mover uma captura pronta para o Lixo | ⇧⌘⌫ | Use o botão |

No Ubuntu, coloque o ponteiro sobre a captura pronta antes de pressionar Esc ou Espaço. Você pode mudar os atalhos nos Ajustes. Todo o resto está no [guia (em inglês)](../GUIDE.md).

## Privacidade

Suas capturas e ajustes ficam no seu computador. O ShoClip só se conecta para se atualizar: ao iniciar e a cada hora, pergunta ao GitHub se há uma nova versão, e baixa quando você pede. Você pode desativar a verificação automática nos Ajustes. O que você entrega a um agente vai para o serviço de IA que ele usa. Para mais detalhes, veja a [política de privacidade (em inglês)](https://shoclip.pages.dev/privacy).

## Limitações conhecidas

- Não há som, câmera nem edição.
- Um GIF para ao chegar a 1 minuto. Nos Ajustes, você pode aumentar para até 10. Um MP4 começa sem limite.
- No Ubuntu, os vídeos são salvos só em MP4 (VP9). Alguns serviços, como o X, pedem H.264, então converta o vídeo antes de publicar.
- No Ubuntu, os agentes e o comando `shoclip` podem capturar uma tela ou parte dela, mas não uma janela.
- A versão para Ubuntu foi testada em uma máquina virtual arm64, mas ainda não em um PC x64.

## Contribuir

O [CONTRIBUTING.md](../../CONTRIBUTING.md) explica a preparação, as verificações e os documentos de design (em japonês).

## Licença

[MIT](../../LICENSE). As licenças das bibliotecas usadas estão no app, em Ajustes > Sobre.

O ShoClip é um projeto não oficial, sem vínculo com a Anthropic, a OpenAI, o Google, a xAI ou o OpenCode, nem endosso deles. Os nomes e logotipos dos produtos pertencem aos seus donos.
