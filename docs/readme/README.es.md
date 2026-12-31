<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">La herramienta de captura para agentes de IA</p>

<p align="center"><a href="https://shoclip.pages.dev/es/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#instalación"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#instalación"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#conecta-tu-agente"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#conecta-tu-agente"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#conecta-tu-agente"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#conecta-tu-agente"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#conecta-tu-agente"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  Español |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## Captura la pantalla y pásasela a tu agente

Arrastra para capturar una parte de la pantalla y pégala en tu agente de IA. El agente también puede capturarla por sí mismo para comprobar su trabajo.

<p align="center"><img src="../images/story.es.webp" width="840" alt="Se graba un gráfico cuyo globo sale cortado en el borde derecho, se arrastra el vídeo a un agente, y el agente lo corrige y hace una captura para comprobar su propio trabajo"></p>

ShoClip es una app de escritorio gratuita para macOS y Ubuntu que vive en la barra de menús, con un comando `shoclip` para la terminal. No hace falta una cuenta y ShoClip nunca envía tus capturas a ningún sitio.

- **[Descargar para Mac](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (chip de Apple, macOS 14 o posterior)
- **[Descargar para Linux](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 o posterior, x64)

Para arm64 y otras formas de instalarlo, consulta [Instalación](#instalación).

## Qué puedes hacer

### Captura y pásalo

<img src="../images/paste.es.webp" width="552" alt="Una imagen capturada se pega con ⌘V en el campo de un agente">

- Pulsa ⇧⌘1 y arrastra para capturar una imagen, o ⇧⌘2 y arrastra para grabar un vídeo. La grabación empieza al soltar y termina al pulsar Detener.
- Pega con ⌘V en el campo del agente o arrastra la captura desde las pinzas del cangrejo. El archivo también se queda en el escritorio, o en la carpeta que elijas.
- Si tu agente no puede ver vídeos, [conéctalo por MCP](#conecta-tu-agente) y pídele «mira lo que acabo de capturar». Recibirá imágenes de los momentos en que cambió la pantalla.
- Pega la misma captura en Slack o en una pull request de GitHub para enseñársela a otras personas.

### Tu agente también puede capturar

<img src="../images/ask.es.webp" width="552" alt="Un agente hace una captura, encuentra un botón mal colocado y lo corrige">

[Conectado por MCP](#conecta-tu-agente), el agente hace capturas y graba la pantalla para comprobar que su trabajo se ve bien. Pídele algo como «haz una captura del simulador y revisa los márgenes». Mientras graba, verás un marco rojo y un botón Detener, y puedes pararlo tú.

### La prueba, en vídeo

<img src="../images/proof.es.webp" width="552" alt="Un test se ejecuta en la terminal mientras ShoClip graba la ventana, y se guarda after.mp4">

Cuando tu agente diga «funciona», compruébalo con tus propios ojos. El comando `shoclip` graba mientras se ejecuta un test u otro comando, guarda un MP4 y termina con el código de salida de ese comando.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

En Ubuntu, usa `--region 0,0,640,720` en lugar de `--window`.

### Varias a la vez

Empieza otra grabación o captura una imagen mientras grabas. Cada grabación tiene su propio botón Detener, y las capturas terminadas aparecen una al lado de otra. También puedes mover la zona o cambiar su tamaño mientras grabas.

## Conecta tu agente

En Ajustes > Agentes, elige tu agente y haz clic en Ejecutar en Terminal. También puedes ejecutar tú el comando correspondiente:

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

Para cualquier otro agente, registra `shoclip mcp`, con la ruta completa de arriba, como servidor stdio.

Las capturas de los agentes están activadas al principio. Mientras lo estén, otros programas de tu ordenador también pueden capturar a través de ShoClip. Puedes desactivarlas en Ajustes > Agentes.

## Instalación

### macOS

Necesitas un Mac con chip de Apple y macOS 14 o posterior. Descarga [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg), ábrelo y arrastra ShoClip a Aplicaciones. La primera vez, macOS pide permiso para grabar la pantalla.

Para usar el comando `shoclip`, crea un enlace:

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

Necesitas Ubuntu 26.04 o posterior con el escritorio estándar. Descarga el paquete para [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) o [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) e instálalo con apt. Incluye el comando `shoclip`.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### Instalar con un comando

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

En ambos sistemas, esta línea instala la app y el comando `shoclip`. Ejecútala de nuevo para actualizar.

ShoClip busca nuevas versiones por sí mismo. Cuando haya una, puedes actualizar desde su menú.

### Compilar desde el código fuente

Necesitas [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, [pnpm](https://pnpm.io) y, en un Mac, las herramientas de línea de comandos de Xcode.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## Atajos

| | Mac | Ubuntu |
| --- | --- | --- |
| Capturar una imagen | ⇧⌘1 | Ctrl+Shift+1 |
| Grabar un vídeo | ⇧⌘2 | Ctrl+Shift+2 |
| Cancelar la selección | Esc | Esc |
| Cerrar una captura terminada | Esc | Esc |
| Reproducir o pausar un vídeo terminado | Space | Space |
| Mover una captura terminada a la papelera | ⇧⌘⌫ | Usa el botón |

En Ubuntu, pon el puntero sobre la captura terminada antes de pulsar Esc o Espacio. Puedes cambiar los atajos en Ajustes. Todo lo demás está en la [guía (en inglés)](../GUIDE.md).

## Privacidad

Tus capturas y ajustes se quedan en tu ordenador. ShoClip solo se conecta para actualizarse: al iniciarse y cada hora pregunta a GitHub si hay una versión nueva, y la descarga cuando tú se lo dices. Puedes desactivar la comprobación automática en Ajustes. Lo que le pasas a un agente va al servicio de IA que utiliza. Para más detalles, consulta la [política de privacidad (en inglés)](https://shoclip.pages.dev/privacy).

## Limitaciones conocidas

- No graba sonido ni cámara, y no tiene edición.
- Un GIF se detiene al llegar a 1 minuto. En Ajustes puedes ampliarlo hasta 10. Un MP4 no tiene límite al principio.
- En Ubuntu, los vídeos solo se guardan en MP4 (VP9). Algunos servicios, como X, piden H.264, así que convierte el vídeo antes de publicarlo.
- En Ubuntu, los agentes y el comando `shoclip` pueden capturar una pantalla o una parte de ella, pero no una ventana.
- La versión para Ubuntu se ha probado en una máquina virtual arm64, pero todavía no en un PC x64.

## Contribuir

[CONTRIBUTING.md](../../CONTRIBUTING.md) explica la preparación, las comprobaciones y los documentos de diseño (en japonés).

## Licencia

[MIT](../../LICENSE). Las licencias de las bibliotecas que usa aparecen en la app, en Ajustes > Acerca de.

ShoClip es un proyecto no oficial, sin relación con Anthropic, OpenAI, Google, xAI ni OpenCode, y sin su respaldo. Los nombres y logotipos de los productos pertenecen a sus propietarios.
