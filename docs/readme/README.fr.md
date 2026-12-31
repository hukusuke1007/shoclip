<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">L’outil de capture pour les agents IA</p>

<p align="center"><a href="https://shoclip.pages.dev/fr/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#installation"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#installation"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#connecter-votre-agent"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#connecter-votre-agent"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#connecter-votre-agent"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#connecter-votre-agent"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#connecter-votre-agent"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  Français |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## Capturez l’écran et montrez-le à votre agent

Sélectionnez une partie de l’écran, puis collez-la dans votre agent IA. L’agent peut aussi capturer l’écran lui-même pour vérifier son travail.

<p align="center"><img src="../images/story.fr.webp" width="840" alt="On filme un graphique dont l’infobulle est coupée au bord droit, on glisse la vidéo vers un agent, puis l’agent corrige le défaut et fait une capture pour vérifier son travail"></p>

ShoClip est une app de bureau gratuite pour macOS et Ubuntu, installée dans la barre des menus et accompagnée d’une commande `shoclip`. Aucun compte n’est nécessaire, et ShoClip n’envoie jamais vos captures nulle part.

- **[Télécharger pour Mac](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (puce Apple, macOS 14 ou version ultérieure)
- **[Télécharger pour Linux](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 ou version ultérieure, x64)

Pour arm64 et les autres méthodes, consultez [Installation](#installation).

## Ce que vous pouvez faire

### Capturez, donnez

<img src="../images/paste.fr.webp" width="552" alt="Une image capturée est collée avec ⌘V dans la zone de saisie d’un agent">

- Appuyez sur ⇧⌘1 et faites glisser pour prendre une image, ou sur ⇧⌘2 pour une vidéo. L’enregistrement commence quand vous relâchez et se termine quand vous cliquez sur Arrêter.
- Collez avec ⌘V dans la zone de saisie de l’agent, ou faites glisser la capture depuis les pinces du crabe. Le fichier reste aussi sur le bureau, ou dans le dossier de votre choix.
- Si votre agent ne peut pas lire les vidéos, [connectez-le via MCP](#connecter-votre-agent) et demandez-lui « regarde ce que je viens de capturer ». Il reçoit des images des moments où l’écran a changé.
- Collez la même capture dans Slack ou dans une pull request GitHub pour la montrer à d’autres personnes.

### Votre agent peut aussi capturer

<img src="../images/ask.fr.webp" width="552" alt="Un agent prend une capture, repère un bouton mal placé et le corrige">

[Connecté via MCP](#connecter-votre-agent), l’agent prend des captures et enregistre l’écran pour vérifier que son travail s’affiche bien. Demandez par exemple « capture le simulateur et vérifie les marges ». Pendant qu’il enregistre, un cadre rouge et un bouton Arrêter sont affichés, et vous pouvez l’arrêter.

### La preuve en vidéo

<img src="../images/proof.fr.webp" width="552" alt="Un test s’exécute dans un terminal pendant que ShoClip enregistre la fenêtre, et after.mp4 est créé">

Quand votre agent dit « ça marche », vérifiez-le de vos yeux. La commande `shoclip` enregistre pendant qu’un test ou une autre commande s’exécute, garde le résultat en MP4 et renvoie le code de sortie de cette commande.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

Sous Ubuntu, utilisez `--region 0,0,640,720` à la place de `--window`.

### Plusieurs à la fois

Lancez un autre enregistrement ou prenez une image pendant que vous enregistrez. Chaque enregistrement a son propre bouton Arrêter, et les captures terminées s’alignent côte à côte. Vous pouvez aussi déplacer ou redimensionner la zone en cours d’enregistrement.

## Connecter votre agent

Dans Réglages > Agents, choisissez votre agent et cliquez sur Exécuter dans Terminal. Vous pouvez aussi exécuter vous-même la commande correspondante :

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

Pour tout autre agent, déclarez `shoclip mcp`, avec le chemin complet ci-dessus, comme serveur stdio.

La capture par les agents est activée au départ. Tant qu’elle l’est, les autres programmes de votre ordinateur peuvent aussi capturer via ShoClip. Vous pouvez la désactiver dans Réglages > Agents.

## Installation

### macOS

Il vous faut un Mac avec puce Apple et macOS 14 ou version ultérieure. Téléchargez [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg), ouvrez-le et faites glisser ShoClip dans Applications. À la première capture, macOS demande l’autorisation d’enregistrer l’écran.

Pour utiliser la commande `shoclip`, créez un lien :

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

Il vous faut Ubuntu 26.04 ou version ultérieure avec le bureau standard. Téléchargez le paquet [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) ou [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) et installez-le avec apt. Il contient la commande `shoclip`.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### Installer avec une commande

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

Sur les deux systèmes, cette ligne installe l’app et la commande `shoclip`. Relancez-la pour mettre à jour.

ShoClip cherche lui-même les nouvelles versions. Quand il y en a une, vous pouvez la mettre en place depuis son menu.

### Compiler depuis les sources

Il vous faut [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, [pnpm](https://pnpm.io) et, sur un Mac, les outils en ligne de commande de Xcode.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## Raccourcis

| | Mac | Ubuntu |
| --- | --- | --- |
| Prendre une image | ⇧⌘1 | Ctrl+Shift+1 |
| Enregistrer une vidéo | ⇧⌘2 | Ctrl+Shift+2 |
| Annuler la sélection | Esc | Esc |
| Fermer une capture terminée | Esc | Esc |
| Lire ou mettre en pause une vidéo terminée | Space | Space |
| Placer une capture terminée dans la corbeille | ⇧⌘⌫ | Utilisez le bouton |

Sous Ubuntu, placez le pointeur sur la capture terminée avant d’appuyer sur Échap ou Espace. Les raccourcis se changent dans les Réglages. Tout le reste se trouve dans le [guide (en anglais)](../GUIDE.md).

## Confidentialité

Vos captures et vos réglages restent sur votre ordinateur. ShoClip ne se connecte que pour les mises à jour : au démarrage et toutes les heures, il demande à GitHub s’il existe une nouvelle version, et la télécharge quand vous le lui dites. Vous pouvez désactiver la vérification automatique dans les Réglages. Ce que vous donnez à un agent est envoyé au service d’IA qu’il utilise. Pour en savoir plus, lisez la [politique de confidentialité (en anglais)](https://shoclip.pages.dev/privacy).

## Limites connues

- Il n’y a ni son, ni caméra, ni montage.
- Un GIF s’arrête au bout de 1 minute. Vous pouvez aller jusqu’à 10 dans les réglages. Un MP4 n’a pas de limite au départ.
- Sous Ubuntu, les vidéos sont uniquement en MP4 (VP9). Certains services, comme X, demandent du H.264 : convertissez la vidéo avant de la publier.
- Sous Ubuntu, les agents et la commande `shoclip` peuvent capturer un écran ou une partie d’un écran, mais pas une fenêtre.
- La version Ubuntu a été testée dans une machine virtuelle arm64, mais pas encore sur un PC x64.

## Contribuer

[CONTRIBUTING.md](../../CONTRIBUTING.md) décrit la mise en place, les vérifications et les documents de conception (en japonais).

## Licence

[MIT](../../LICENSE). Les licences des bibliothèques utilisées sont indiquées dans l’app, dans Réglages > À propos.

ShoClip est un projet non officiel, sans lien avec Anthropic, OpenAI, Google, xAI ou OpenCode, ni approbation de leur part. Les noms et logos des produits appartiennent à leurs propriétaires.
