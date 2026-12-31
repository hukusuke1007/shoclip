<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">Lo strumento di acquisizione per agenti IA</p>

<p align="center"><a href="https://shoclip.pages.dev/it/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#installazione"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#installazione"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#collega-il-tuo-agente"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#collega-il-tuo-agente"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#collega-il-tuo-agente"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#collega-il-tuo-agente"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#collega-il-tuo-agente"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  <a href="README.ko.md">한국어</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  Italiano |
  <a href="README.pt.md">Português</a>
</p>

---

## Acquisisci lo schermo e passalo al tuo agente

Trascina per acquisire una parte dello schermo e incollala nel tuo agente IA. L’agente può anche acquisire lo schermo da solo per verificare il suo lavoro.

<p align="center"><img src="../images/story.it.webp" width="840" alt="Si registra un grafico il cui fumetto viene tagliato sul bordo destro, si trascina il video su un agente, che corregge il difetto e fa uno screenshot per controllare il proprio lavoro"></p>

ShoClip è un’app desktop gratuita per macOS e Ubuntu che resta nella barra dei menu, con un comando `shoclip` per il terminale. Non serve un account e ShoClip non invia mai le tue acquisizioni da nessuna parte.

- **[Scarica per Mac](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (chip Apple, macOS 14 o successivo)
- **[Scarica per Linux](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 o successivo, x64)

Per arm64 e altri modi di installarla, vedi [Installazione](#installazione).

## Cosa puoi fare

### Acquisisci e passa

<img src="../images/paste.it.webp" width="552" alt="Un’immagine acquisita viene incollata con ⌘V nel campo di un agente">

- Premi ⇧⌘1 e trascina per acquisire un’immagine, oppure ⇧⌘2 e trascina per registrare un video. La registrazione inizia quando rilasci e finisce quando premi Interrompi.
- Incolla con ⌘V nel campo dell’agente, oppure trascina l’acquisizione dalle chele del granchio. Il file resta anche sulla Scrivania, o nella cartella che scegli.
- Se il tuo agente non può guardare i video, [collegalo via MCP](#collega-il-tuo-agente) e chiedigli «guarda quello che ho appena acquisito». Riceverà le immagini dei momenti in cui lo schermo è cambiato.
- Incolla la stessa acquisizione in Slack o in una pull request di GitHub per mostrarla ad altre persone.

### Anche il tuo agente può acquisire

<img src="../images/ask.it.webp" width="552" alt="Un agente fa uno screenshot, trova un pulsante fuori posto e lo corregge">

[Collegato via MCP](#collega-il-tuo-agente), l’agente fa screenshot e registra lo schermo per verificare che il suo lavoro appaia come previsto. Chiedi per esempio «fai uno screenshot del simulatore e controlla i margini». Mentre registra vedi una cornice rossa e un pulsante Interrompi, e puoi fermarlo.

### La prova in video

<img src="../images/proof.it.webp" width="552" alt="Un test è in esecuzione nel terminale mentre ShoClip registra la finestra, e viene salvato after.mp4">

Quando l’agente dice «funziona», verificalo con i tuoi occhi. Il comando `shoclip` registra mentre un test o un altro comando è in esecuzione, salva un MP4 e termina con il codice di uscita di quel comando.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

Su Ubuntu, usa `--region 0,0,640,720` al posto di `--window`.

### Più di una alla volta

Avvia un’altra registrazione o acquisisci un’immagine mentre ne è in corso una. Ogni registrazione ha il proprio pulsante Interrompi e le acquisizioni finite si affiancano. Durante la registrazione puoi anche spostare o ridimensionare l’area.

## Collega il tuo agente

In Impostazioni > Agenti, scegli il tuo agente e fai clic su Esegui nel Terminale. Oppure esegui tu il comando corrispondente:

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

Per qualsiasi altro agente, registra `shoclip mcp`, con il percorso completo qui sopra, come server stdio.

L’acquisizione da parte degli agenti all’inizio è attiva. Finché lo è, anche altri programmi sul computer possono acquisire tramite ShoClip. Puoi disattivarla in Impostazioni > Agenti.

## Installazione

### macOS

Servono un Mac con chip Apple e macOS 14 o successivo. Scarica [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg), aprilo e trascina ShoClip in Applicazioni. La prima volta, macOS chiede il permesso di registrare lo schermo.

Per usare il comando `shoclip`, crea un collegamento:

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

Serve Ubuntu 26.04 o successivo con il desktop standard. Scarica il pacchetto per [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) o [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) e installalo con apt. Include il comando `shoclip`.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### Installa con un comando

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

Su entrambi i sistemi, questa riga installa l’app e il comando `shoclip`. Eseguila di nuovo per aggiornare.

ShoClip cerca da solo le nuove versioni. Quando ce n’è una, puoi aggiornare dal suo menu.

### Compila dai sorgenti

Servono [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, [pnpm](https://pnpm.io) e, su un Mac, gli strumenti da riga di comando di Xcode.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## Abbreviazioni

| | Mac | Ubuntu |
| --- | --- | --- |
| Acquisire un’immagine | ⇧⌘1 | Ctrl+Shift+1 |
| Registrare un video | ⇧⌘2 | Ctrl+Shift+2 |
| Annullare la selezione | Esc | Esc |
| Chiudere un’acquisizione finita | Esc | Esc |
| Riprodurre o mettere in pausa un video finito | Space | Space |
| Spostare un’acquisizione finita nel Cestino | ⇧⌘⌫ | Usa il pulsante |

Su Ubuntu, porta il puntatore sull’acquisizione finita prima di premere Esc o Spazio. Puoi cambiare le abbreviazioni nelle Impostazioni. Tutto il resto è nella [guida (in inglese)](../GUIDE.md).

## Privacy

Le acquisizioni e le impostazioni restano sul tuo computer. ShoClip si connette solo per gli aggiornamenti: all’avvio e ogni ora chiede a GitHub se c’è una nuova versione, e la scarica quando glielo dici tu. Puoi disattivare il controllo automatico nelle Impostazioni. Ciò che passi a un agente va al servizio di IA che usa. Per i dettagli, leggi l’[informativa sulla privacy (in inglese)](https://shoclip.pages.dev/privacy).

## Limiti noti

- Non ci sono audio, fotocamera o montaggio.
- Una GIF si ferma dopo 1 minuto. Nelle Impostazioni puoi arrivare fino a 10. Un MP4 all’inizio non ha limiti.
- Su Ubuntu i video sono solo in MP4 (VP9). Alcuni servizi, come X, richiedono H.264: converti il video prima di pubblicarlo.
- Su Ubuntu, gli agenti e il comando `shoclip` possono acquisire uno schermo o una sua parte, ma non una finestra.
- La versione per Ubuntu è stata provata in una macchina virtuale arm64, ma non ancora su un PC x64.

## Contribuire

[CONTRIBUTING.md](../../CONTRIBUTING.md) descrive la preparazione, i controlli da eseguire e i documenti di progettazione (in giapponese).

## Licenza

[MIT](../../LICENSE). Le licenze delle librerie usate sono elencate nell’app, in Impostazioni > Informazioni.

ShoClip è un progetto non ufficiale, non affiliato ad Anthropic, OpenAI, Google, xAI o OpenCode, né approvato da loro. I nomi e i loghi dei prodotti appartengono ai rispettivi proprietari.
