# Orkestri extensions

The registry of Orkestri extensions: themes, terminal presets, prompts and apps. Orkestri reads `index.json` from this
repository (Loja › Disponíveis, the store), checks its signature, and installs a package only when its size, sha256 and its
publisher's signature match the index.

| Extension | What it adds |
| --- | --- |
| [`orkestri.sepia`](extensions/orkestri.sepia) | A warm paper theme |
| [`ht-yarll.marble-atrium`](extensions/ht-yarll.marble-atrium) | A light polished-stone theme: marble white, travertine and warm stone, deep charcoal ink |
| [`orkestri.duck-mode`](extensions/orkestri.duck-mode) | Two dark themes, Duck in the Dream and Duck in the Lake: the colours of [Duck Mode!](https://marketplace.visualstudio.com/items?itemName=MEvesalTR.duck-mode-vscode) by MEvesalTR (MIT) |
| [`orkestri.lucid-volcano`](extensions/orkestri.lucid-volcano) | Two dark themes, Lava and Magma, with a pink-red accent: the palette of [Lucid Volcano](https://marketplace.visualstudio.com/items?itemName=MarcosGabriel.lucid-volcano) by Marcos Gabriel (its colours only; the original states no licence) |
| [`orkestri.vscodium`](extensions/orkestri.vscodium) | VSCodium (MIT) inside a card as its own window, no server; the portable build is downloaded on first start and checked against its pinned sha256 |
| [`orkestri.zed`](extensions/orkestri.zed) | Zed (open source) inside a card as its own window, one per card; the official build is downloaded when installed and checked against its pinned sha256 |
| [`orkestri.wezterm`](extensions/orkestri.wezterm) | WezTerm (MIT) inside a card as its own window, one per card, its text following the canvas zoom; linked terminals run command lines in it and read its screen |
| [`orkestri.alacritty`](extensions/orkestri.alacritty) | Alacritty (Apache-2.0 or MIT) inside a card as its own window, one per card, its text following the canvas zoom; linked terminals type command lines into it |
| [`orkestri.warp-oss`](extensions/orkestri.warp-oss) | Warp (open-source build): Warp's AGPL client, built by this repository's `build-warp` workflow (`tools/warp/`), in a card as its own window, one per card; not made or endorsed by Warp. The build's release holds its source |
| [`orkestri.files`](extensions/orkestri.files) | A sample app: a local static page served by Python in a card |
| [`orkestri.n8n`](extensions/orkestri.n8n) | [n8n](https://n8n.io) (fair-code, Sustainable Use License) on this computer only, its editor in a card; linked terminals list, create and run workflows. Uses the computer's Node.js 24 or the official portable one, then installs n8n from npm into Orkestri's profile. Not made or endorsed by n8n GmbH |
| [`orkestri.drawio`](extensions/orkestri.drawio) | [draw.io](https://www.drawio.com) (diagrams.net, Apache-2.0) in a card, each card a diagram file of the workspace saved as you draw; linked terminals add shapes and arrows, read, load, import Mermaid or CSV and export PNG, SVG or PDF. Downloads draw.io's official `draw.war` when installed, then runs offline. Not made or endorsed by JGraph |
| [`orkestri.figcraft`](extensions/orkestri.figcraft) | [FigCraft](https://github.com/storytold/figcraft) by ArtCraft (MIT or Apache-2.0), interface design and prototyping, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.photocraft`](extensions/orkestri.photocraft) | [PhotoCraft](https://github.com/storytold/photocraft) by ArtCraft (MIT or Apache-2.0), a photo editor, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.anicraft`](extensions/orkestri.anicraft) | [AniCraft](https://github.com/storytold/anicraft) by ArtCraft (MIT or Apache-2.0), a 2D animation editor, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.filmcraft`](extensions/orkestri.filmcraft) | [FilmCraft](https://github.com/storytold/filmcraft) by ArtCraft (MIT or Apache-2.0), a nonlinear video editor, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.vectorcraft`](extensions/orkestri.vectorcraft) | [VectorCraft](https://github.com/storytold/vectorcraft) by ArtCraft (MIT or Apache-2.0), vector art, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.gridcraft`](extensions/orkestri.gridcraft) | [GridCraft](https://github.com/storytold/gridcraft) by ArtCraft (MIT or Apache-2.0), a spreadsheet, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.wordcraft`](extensions/orkestri.wordcraft) | [WordCraft](https://github.com/storytold/wordcraft) by ArtCraft (MIT or Apache-2.0), a word processor, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.deckcraft`](extensions/orkestri.deckcraft) | [DeckCraft](https://github.com/storytold/deckcraft) by ArtCraft (MIT or Apache-2.0), presentations, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.soundcraft`](extensions/orkestri.soundcraft) | [SoundCraft](https://github.com/storytold/soundcraft) by ArtCraft (MIT or Apache-2.0), a digital audio workstation, inside a card as its own window; linked terminals open it beside them (`orkestri app`) and drive it while you watch. Downloads its official portable build, pinned by sha256. Not made or endorsed by ArtCraft |
| [`orkestri.token-meter`](extensions/orkestri.token-meter) | Medidor de tokens: a pill over each agent terminal with its conversation's tokens, cost (Claude models at API prices) and context in use; nothing runs |
| [`orkestri.uptime`](extensions/orkestri.uptime) | Uptime: a card reading an [Uptime Kuma](https://github.com/louislam/uptime-kuma) status page from outside, each monitor up or down, uptime, ping and beats, told when one goes down; nothing runs |
| [`orkestri.print3d`](extensions/orkestri.print3d) | Impressão 3D: the model a linked agent writes in the workspace's folder shown live (three.js) with its overhangs, a G-code's layers, a Klipper/Moonraker printer (Creality K1C) with its camera; and OrcaSlicer (AGPL-3.0) in a card, the installed copy or its official portable build |
| [`orkestri.drawdb`](extensions/orkestri.drawdb) | [drawDB](https://github.com/drawdb-io/drawdb) (AGPL-3.0, v1.9.0 with a small patch shipped in the package) in a card; linked terminals import SQL and add tables and relationships while you watch. Not made or endorsed by drawDB |
| [`orkestri.reacut`](extensions/orkestri.reacut) | [ReaCut](https://github.com/Xiangyu-CAS/ReaCut) (MIT), the AI video editor, as its own window in a card, built with Orkestri's colours (`tools/reacut`); agents use its MCP. Not made or endorsed by its author |
| [`orkestri.voicestudio`](extensions/orkestri.voicestudio) | [VoiceStudio](https://github.com/debpalash/VoiceStudio) (AGPL-3.0), local voices, dubbing and transcription, as its own window in a card; agents call its local API. Not made or endorsed by its author |
| [`orkestri.gitlab`](extensions/orkestri.gitlab) | GitLab: a project's pipelines live (stages, jobs, logs, retry, cancel) and its open merge requests in a card, straight from GitLab's API with your token; nothing runs. Not made or endorsed by GitLab |
| [`orkestri.airflow`](extensions/orkestri.airflow) | Airflow: an Apache Airflow 2 or 3's DAGs in a card (runs grid, trigger, pause, clear, logs) through a small local proxy; linked agents read and trigger them. Not made or endorsed by the Apache Software Foundation |
| [`orkestri.openrouter`](extensions/orkestri.openrouter) | OpenRouter: your API keys' limits and usage, credits and usage by model in a card; nothing runs. Not made or endorsed by OpenRouter |
| [`orkestri.dbeaver`](extensions/orkestri.dbeaver) | [DBeaver](https://github.com/dbeaver/dbeaver) Community (Apache-2.0) inside a card as its own window, its data kept in Orkestri's profile; downloads its official portable build, pinned by sha256. Not made or endorsed by DBeaver Corp. |

## Layout

```
index.json, index.json.sig     what the app reads; written and signed by the maintainers (never by a pull request)
publishers/<name>.json         { "key": "<ed25519 public key, base64>", "github": "<GitHub login>" }
extensions/<id>/               orkestri-extension.json, README.md, icon.png, release.json (+ CHANGELOG.md)
tools/registry.mjs             the checker CI runs, and the commands below (Node 20 or later, no dependencies)
```

`release.json` says where the package is and pins it:

```json
{ "version": "1.0.0", "package": "https://github.com/<you>/<repo>/releases/download/<tag>/<id>-<version>.zip",
  "size": 5841, "sha256": "<hex>", "signature": "<ed25519 signature of the zip's bytes, base64>" }
```

## Adding an extension

1. **A key, once.** `node tools/registry.mjs keygen <file>` writes your private key to `<file>` and prints the public
   half. Keep the file outside every repository and back it up: every version you publish is signed with it.
2. **Register as a publisher** (first pull request only): add `publishers/<name>.json` with that public key and your
   GitHub login. `<name>` is the first part of your extension ids (`<name>.<extension>`).
3. **Package it.** A zip with `orkestri-extension.json`, `README.md` and `icon.png` (PNG, 128×128) at its root, plus
   the files it names. On Windows: `tar -a -cf <id>-<version>.zip -C <folder> .`; elsewhere:
   `cd <folder> && zip -r ../<id>-<version>.zip .`
4. **Host the zip** at a stable https address: a release asset of a public repository of yours is ideal. Never replace
   a published file: its sha256 is pinned, a new version is a new file.
5. **Fill its folder:** `node tools/registry.mjs add <zip> <private key file> <https address>` checks the package,
   signs it and writes `extensions/<id>/` (manifest, README, icon, release.json).
6. **Check, then open the pull request:** `node tools/registry.mjs check --packages <folder holding the zip>`. One
   extension per pull request; a new version updates the extension's folder and raises its `version`.

## Manifest rules

The app enforces these at install, and CI enforces the same ones (plus the registry's own) on every pull request. An
unknown key, kind, permission, contribution or colour token is refused, not ignored.

```json
{
  "id": "orkestri.sepia",
  "name": "Orkestri Sépia",
  "version": "1.0.0",
  "publisher": "orkestri",
  "description": "A warm paper theme.",
  "minAppVersion": "0.1.0",
  "kinds": ["contributions"],
  "permissions": [],
  "icon": "icon.png",
  "agents": false,
  "contributes": { "themes": [{ "id": "sepia", "label": "Sépia", "base": "light", "colors": { "accent": "#a0522d" } }] }
}
```

- `id`: `publisher.name`, each part lower-case letters, digits and dashes (at most 40, not starting with a dash);
  `publisher` is its first part, a registered publisher. The folder is named after the id.
- `name`: 1 to 100 characters; `description`: up to 500; `version` and `minAppVersion`: `x.y.z`.
- `author` (optional, 1 to 100 characters) and `authorUrl` (optional, an https address): who made the content, when
  that is not the publisher (a theme's colours, a port of someone's work). The store shows "por <author>" in place of
  the publisher, and "publicado por <publisher>" in the entry's details; the publisher still signs the package.
- `icon` (required): a PNG or SVG file of the package up to 64 KB (`icon.png`, 128×128, is the usual one), or the
  name of a Lucide glyph Orkestri knows (`palette`, `code`, `globe`...). The store shows it beside the name and the
  author; the index carries it (a file as a `data:` address, so the index's signature covers it).
- `agents` (required): whether the agents in Orkestri's terminals can use the extension. `false` when it is for the
  person only (a theme, a preset); `{ "manual": "AGENTS.md" }` when agents can use it: a UTF-8 file of the package, at
  most 4 KB, their manual. Write it for an agent: what it can do with the extension and how it reaches it (how it shows
  in `orkestri list`, each command with one short example, what it answers). Orkestri adds the manual of every
  installed, enabled extension to the skill its agents read, so keep it short.
- `kinds`: `contributions` (data only, no code runs) and/or `app` (a local program shown in a card). `plugin` is not
  supported yet.
- `contributes`:

| Key | Kind | Fields |
| --- | --- | --- |
| `themes` | contributions | `id`, `label`, `base` (`light` or `dark`), `colors`: tokens over the base, each `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`; optional `backdrop` (behind the canvas's grid) and `terminalBackdrop` (behind the terminals' text): `{ "template": "<drift, bokeh, aurora, stars, rain, waves, pulse, ripples, glow, smoke or fog>" }` or `{ "file": "<png, jpg, jpeg, webp, gif or mp4 of the package, 20 MB at most>" }`, with `fit` (`cover`, `contain`, `stretch`), `dim` (0 to 1), `blur` (0 to 40, still pictures) and `grid` (`true`/`false`); the file must be in the package (Orkestri's docs/themes.md, "Backdrops") |
| `terminalPresets` | contributions | `id`, `name`, `command`, optional `icon` |
| `prompts` | contributions | `name`, optional `description`, `file` (a UTF-8 file inside the package, up to 256 KB) |
| `apps` | app | `id`, `name`, `command`, `args`, optional `env`, `cwd`, `port` (`"auto"` or 1024–65535), `health` and `path` (start with `/`), `startTimeoutMs` (at most 300000), `icon` (required: the Lucide glyph of its row in the canvas's Adicionar menu and of its card), `setup`, `download`, `runtime`, `controller` (below); for a window app also `window`, `defaults`, `openFolder`, `zoom`, `typeRun`, `kind` (below) |
| `cards` | app | `id`, `kind` (a card Orkestri draws itself that the extension unlocks: `notebookCell`), what that card runs on: `path` (a folder of the package), or `download` and `setup`, and its `controller` (required, below); or `{ id, kind: "serviceBlock", service }` (Orkestri 0.1.11): blocks of a service app of the package (below) |

Theme tokens: `background`, `canvas_bg`, `grid_line`, `bg`, `bg_elevated`, `bg_hover`, `bg_active`, `fg`, `fg_muted`,
`fg_subtle`, `border`, `border_strong`, `accent`, `accent_soft`, `destructive`, `warning`, `success`, `sidebar_bg`,
`sidebar_fg`, `sidebar_hover`, `sidebar_active`, `sidebar_border`, `rope`, `terminal_paper`, `note_paper`, `note_ink`,
`glass_rgb`, `glass_highlight`, `icon`, `icon_soft`, `icon_softer`, `paper`.

An app's `command`, `args`, `env` and `cwd` may use `${port}` (a free port of 127.0.0.1), `${token}` (a secret kept
between starts), `${extensionPath}` and `${dataPath}` (the extension's own data folder). The program runs with no
console window and ends with the extension or with Orkestri; it is ready when its `health` path answers on its port.

`setup`: a list of `{ "command", "args", "env" }` run in order, with no console window, as soon as the extension is
installed or enabled (after its `download`), each required to succeed (`${extensionPath}`, `${dataPath}`, `${appPath}`).
They run again only when they, the program or the extension's version change. Use it for what the program needs once
(VSCodium installs its bridge extension with its own command line, headless; n8n installs itself with npm into
`${dataPath}`, never globally). A web app may have a `download` and `setup` too, and `${appPath}` then reaches its
`command`, `args` and `env`.

`runtime` (Orkestri 0.1.5): an interpreter the computer may already have, so the `download` is fetched only when it
has none. `files` (1 to 4 relative paths) are what its folder holds, the first its program; `version` is the start of
what `<program> --version` answers. A folder on PATH that holds them and answers that version is `${appPath}`;
otherwise `${appPath}` is the download's folder, or the one folder in it holding the files.

```json
"download": { "url": "https://nodejs.org/dist/v24.22.3/node-v24.22.3-win-x64.zip", "sha256": "…", "size": 37762649, "version": "24.22.3" },
"runtime": { "files": ["node.exe", "node_modules/npm/bin/npm-cli.js"], "version": "v24." },
"setup": [{ "command": "${appPath}/node.exe", "args": ["${extensionPath}/launch.js", "install", "${dataPath}", "n8n@2.48.6"] }],
"command": "${appPath}/node.exe", "args": ["${extensionPath}/launch.js", "serve", "${port}", "${token}", "${dataPath}"]
```

`cards` (Orkestri 0.1.6): some cards are Orkestri's own code (an extension cannot draw them) yet exist only for whoever
installs the extension that unlocks them. While no installed, enabled extension names its `kind`, that card is not in
the Adicionar menus, a card of it already on a canvas says the extension is off, and the agents' commands for it
refuse. What the card runs on is best inside the package, `path` (Orkestri 0.1.7): installing the extension then
only unpacks it, and the checker requires that folder in the zip. `orkestri.jupyter` 1.1.0 unlocks the notebook cells
and carries a portable Python with ipykernel in `python/`:

```json
"contributes": { "cards": [{ "id": "jupyter-python", "kind": "notebookCell", "path": "python" }] }
```

Or a `download` and `setup`, prepared as an app's when the extension is installed or enabled (Jupyter 1.0.0 did that);
Orkestri hands the folder (`${appPath}`) to the card. What the card talks to is the package's `controller` (Orkestri
0.1.8), kept alive while the card needs it and spoken to in JSON lines on its stdin and stdout (below); Jupyter 1.2.0's
is `kernel.py`, run by its own Python:

```json
"cards": [{ "id": "jupyter-python", "kind": "notebookCell", "path": "python",
            "controller": { "command": "${appPath}/python.exe", "args": ["-I", "${extensionPath}/kernel.py"] } }]
``` Keep the package within the limits (50 MB zipped, 200 MB
unpacked): leave out bytecode caches, tests and what the card never uses, and no file may hold a path of the machine
it was built on (a pip command launcher does).

A download's file name may hold `+` and `%` (kept as written, never decoded; no `..`, no dot at its end).

A web app runs while a card of it exists (it starts when one is opened or is there when Orkestri starts, and stops
with its last card). Make its `health` answer at once with a page that waits for the real server, as
`orkestri.n8n/launch.js` does. Every app is started with `ORKESTRI_BRIDGE=<port>:<token>`: a program that connects to
`127.0.0.1:<port>`, sends `{"token":"<token>"}` and a newline, then answers one JSON line per request
(`{ "id", "op", "args", "cwd" }` → `{ "id", "ok": true, "text" }` or `{ "id", "ok": false, "error" }`) can be the
app's controller (`"controller": "bridge"`, below); say which ops in the `agents` manual.

**A page per card** (Orkestri 0.1.12): a web app whose `path` names `${card}` gives each card a page of its own
(`orkestri.drawio`: a card is a diagram file). Orkestri fills `${card}` (the card's id, which the controller also gets as
`ORKESTRI_CARD`), `${folder}` (its workspace's folder, percent-encoded) and `${theme}` (`light` or `dark`), and Abrir or
the Adicionar row make a new card each time. One program still serves all the cards. Turn the token into a cookie and
redirect to an address without it, as `orkestri.n8n` and `orkestri.drawio` do: the card shows its address.

```json
"path": "/orkestri/open?t=${token}&card=${card}&folder=${folder}&theme=${theme}"
```

**Window apps** (`"window": true`) show the program's own window in a card instead of a web page: no port, no server,
and they need only `process`. Orkestri catches the window as it is created, strips its frame and keeps it over the
card. Their extra keys:

- `download`: `{ "url": "https://…", "sha256": "<64 lower-case hex>", "size": <bytes>, "version": "<folder name>" }`,
  the program's archive (zip, or a `.war` since Orkestri 0.1.12), fetched when the extension is installed, checked against its size and sha256 and unpacked into the
  profile's `apps\<app id>\<version>`; `${appPath}` is that folder. Needs `network`. The package itself never carries
  the program.
- `defaults`: a folder of the package whose files are copied into `${instancePath}` when they are not there yet (first
  settings; a person's own changes stay). Each card runs its own program, started with its own folder
  `${instancePath}` (`${dataPath}\instances\<card>`): point the program's data there to keep two cards apart.
- `${folder}` in `args`: the card's folder, the workspace's working folder unless the card's sub-bar chose another
  ("Mudar pasta", kept in the card). **Rule: an editor opens the workspace's folder** (Orkestri 0.1.8): an editor or a
  terminal starts on `${folder}`.
- `openFolder`: the arguments that open another folder in the running program (`${folder}`), run as a second start of
  `command`, when the card's folder is changed (VSCodium: `["--reuse-window", "${folder}"]`); without it the program
  starts again on the new folder. An app with `openFolder` must start on `${folder}` too (CI checks it).
- `strip` in a `download` (0 to 3): leading folders of the archive dropped as it is unpacked (WezTerm's zip wraps
  everything in one folder).
- `zoom` (Orkestri 0.1.3): `{ "file": "<relative path in ${instancePath}>", "sizes": { "<key>": <size at zoom 1> } }`,
  a file the program reloads by itself where Orkestri writes the font sizes as the canvas zooms; a `.toml` file holds
  only the sizes, `"font.size"` under `[font]` (Alacritty imports it). Orkestri 0.1.11: `"percent": "<key>"` instead of
  (or with) `sizes`, the program's own zoom of its whole UI, written as a whole percent (Warp:
  `"appearance.window.zoom_level"`); zoom everything the program draws, since a font size alone leaves its tab bar and
  buttons at full size in a card zoomed out.
- `typeRun: true` (Orkestri 0.1.4): a program with no API (Alacritty on Windows): `run` types the line and Enter into
  its window. The one primitive Orkestri offers for agents; anything else is the package's controller.
- `kind: "terminal"` (Orkestri 0.1.9): the program is a terminal, and its card a full Orkestri terminal (below).
- `service: true` (Orkestri 0.1.11), of a web app: it runs while its extension is on, whatever cards there are,
  started once per session and kept warm for every card and agent (n8n). An **item app** `{ "id", "name", "icon",
  "item": "<a service app's id>" }` is a small card Orkestri draws for one thing that service holds (an n8n workflow),
  no page and no program: the service's controller answers `items` (`[{ "ref", "title" }]`), `item <ref>` (`{ "title",
  "lines": [{ "text", "tone" }], "actions": [{ "op", "label" }], "open": "/path" }`, `${token}` in `open` filled by
  Orkestri) and each action's `op <ref>`; a linked terminal's `orkestri code "<card>" <op>` reaches the service with the
  card's item as the first argument.
- A **`serviceBlock` card** `{ "id", "kind": "serviceBlock", "service": "<a service app's id>" }` (Orkestri 0.1.11)
  makes each node type of that service a block of the canvas (n8n's nodes): linked blocks are one item of the service,
  made and run by its controller's ops: `types` (`[{ type, name, category, version, trigger }]`), `type <type>` (the
  node's description: `properties`, `credentials`, `outputs`), `credentials [type]`, `credential-type <type>`,
  `credential-new <type> <name> <JSON>`, `sync <chain JSON>` (`{ workflow, name, blocks, links }`, answering `{ workflow
  }`: made once, updated after), `flow <workflow>` (`{ status, nodes: { <name>: { count, items, error, ms } } }`) and
  `export <workflow>` (an existing one as a chain).

## Write a controller

The rule (Orkestri 0.1.8): **what talks to a program comes with its package**, never in Orkestri. An app whose `agents`
manual offers `orkestri code` ops names its `controller` (or offers only `typeRun`); a card always does. CI refuses it
otherwise. Orkestri passes any op word and its arguments as the agent gave them (`--file path` already read): check
them, and answer the rest with `<op> is not offered by this program: only …`.

- **A program of the package, run once per op**: `"controller": { "command", "args", "env" }`. Orkestri runs
  `command [args…] <op> [op args…]` with no console window, in a job, from the package folder, 30 s at most. Print the
  answer on stdout and exit 0; print why on stderr and exit 1. Placeholders: an app's, plus `${pid}` (the card's
  program) and `${userProfile}` (the person's own profile folder). Zed's and WezTerm's are small Rust programs with
  no dependency, their source in the package's `controller/`; a script run by the package's runtime works the same
  (`"command": "${appPath}/node.exe", "args": ["${extensionPath}/control.js"]`).

  ```json
  "controller": { "command": "${extensionPath}/controller.exe",
                  "env": { "WEZTERM_UNIX_SOCKET": "${userProfile}/.local/share/wezterm/gui-sock-${pid}" } }
  ```
- **The card in its environment**: `ORKESTRI_CARD` (the card), `ORKESTRI_INSTANCE` (its own folder), `ORKESTRI_FOLDER`
  (its folder), `ORKESTRI_CWD` (where the agent ran the command: resolve relative paths against it),
  `ORKESTRI_EXTENSION`, `ORKESTRI_DATA`, `ORKESTRI_APP` (the package, its data, `${appPath}`), `ORKESTRI_PID` and
  `ORKESTRI_WINDOW` (the program and its main window, a decimal handle, 0 while it has none: post keys to it as Zed's
  does), `ORKESTRI_PORT` and `ORKESTRI_TOKEN` (a web app's; never print them).
- **Kept alive**, when the program already runs code of yours: `"controller": "bridge"`, its program answers over
  `ORKESTRI_BRIDGE` (above; VSCodium's bridge extension, n8n's `launch.js`). A card's controller is kept by Orkestri
  and spoken to on stdin/stdout: `{ "id", "op", "args" }` → any `{ "id", "event" }` while it works, then `{ "id",
  "ok", "text" | "error" }`.
- Keep it small and readable: a reviewer reads it (a changed controller is flagged for review), and a binary ships
  with its source and no path of your machine (build with `--remap-path-prefix`).

Packages: at most 50 MB zipped and 200 MB unpacked; no links, no absolute paths or `..`; a `contributions` package
holds only data files (`.json`, `.md`, `.png`, `.svg`, `.txt`) and the files its themes' backdrops name (`.png`,
`.jpg`, `.jpeg`, `.webp`, `.gif`, `.mp4`, 20 MB each).

## Terminal plugins

A window app with `"kind": "terminal"` (WezTerm, Alacritty, Warp) is an Orkestri terminal: Conectar and link chips on
its card, its row in the canvas's **Terminais** menu, linked and listed as a terminal, and the communication skills
(`orkestri list`, `ask`, `see`, `note`, `reply`) work inside it: it **calls** its connections, not only connects. CI
refuses a terminal without a way in for an ask (its `controller` or `typeRun`) or whose `agents` manual lacks a
`## Orkestri inside it` section naming `orkestri list`, `orkestri ask`, `orkestri reply` and `orkestri draw` (an agent in
it draws on Orkestri's own board, a white card linked to it: `orkestri draw "Fluxo" --svg fluxo.svg`).
The recipe:

1. **Pass the environment through to the shell.** Orkestri starts the program with `ORKESTRI_PIPE`,
   `ORKESTRI_TERMINAL_ID` (the card), `ORKESTRI_WORKSPACE_ID`, `ORKESTRI_CLI` (the `orkestri` command), PATH with that
   command's folder first, and the profile's home as `USERPROFILE`. A program that rebuilds its shell's PATH (WezTerm
   and Warp read it from the registry) must put the folder of `ORKESTRI_CLI` first again: WezTerm's `card.lua`
   (`set_environment_variables`), Warp's build patch. Keep `CLAUDE_CONFIG_DIR`, `CLAUDE_SECURESTORAGE_CONFIG_DIR` and
   `CODEX_HOME` as given too: through them Claude Code and Codex in the card are already signed in with the person's
   own login; a program that builds its shell's environment from scratch leaves them asking for one.
2. **Start on the workspace's folder**: `${folder}` in `args`, in a variable of `env` (Warp:
   `"WARP_INITIAL_WORKING_DIR": "${folder}"`) or in `cwd`; CI refuses a terminal that names it nowhere. The card's
   "Mudar pasta" starts the program again on another folder.
3. **The card is found by `ORKESTRI_TERMINAL_ID`**: `orkestri` inside speaks as that card; nothing else to do.
4. **Asks are typed**: the message on one line, then its Enter, through the controller's op `write <text>` (each piece
   as given, `\r` is Enter; WezTerm: `wezterm cli send-text --no-paste`), or with `typeRun`. Readiness: the card is
   ready 10 s after its window is in the card (no bracketed-paste sign, as a native terminal's agent gives).
5. **`check` and `see`** show the controller's `read` (WezTerm: the last 40 lines); without one, nothing (say so).
6. **Check it end to end** on a desktop of its own before submitting: link a native shell to the card; `orkestri list`
   in each shows the other; a reader in the card gets the native one's `orkestri ask "<card>" "…" --async`; its shell
   opens in the workspace's folder.

The full guide is Orkestri's `docs/store.md`, "Terminal plugins".

**Calling the connections from inside it** (Orkestri 0.1.11): the card's `@` tool, or Ctrl Shift 2 with the card
selected, opens the same TERMINAIS/CONEXÕES picker a native terminal has, and the row chosen goes into the program's
input as a tag (`<orkestri-canvas-agent name="X" /> `) **with no Enter**, by the same way in as an ask: so a
controller's `write` sends exactly the text it is given and adds no Enter, and the program takes typed or written text
at its prompt. **An area**: the card is a member of a group like any card and links to a group (its frame or name
pill), a drawing or a region with its Conectar; `orkestri list` inside shows `Equipe (group: …)` and `orkestri ask
"Equipe"` reaches each terminal of it. Check both before submitting: the tag lands in the program's input and nothing
runs; `orkestri list` inside lists the group linked.

## Permissions and review

| Permission | What the person is told it can do |
| --- | --- |
| `process` | run programs on this computer |
| `localhost` | open a local server (127.0.0.1) |
| `network` | reach the internet |
| `files` | read and write files outside its folder |

An app needs `process` and `localhost`. Orkestri asks the person before installing anything that requests a
permission. A permission is a consent, not a sandbox: an app runs with the person's rights, so every one is read by a
maintainer. CI marks a pull request for review, and fails it until a maintainer adds the label `permissions-reviewed`,
when it:

- asks for a permission the previous version did not have, or for `network` at all;
- adds or changes an app's command, arguments, environment, `setup` or `controller`, or the program its `download`
  fetches, or a card's `setup`, `download` or `controller`;
- may serve on anything but 127.0.0.1 (`0.0.0.0`, `::`, another host after `--host`, `--bind` and the like);
- changes a publisher's key or GitHub account, removes something, or touches files outside `extensions/` and
  `publishers/`.

Reviewing an app, a maintainer also checks that its program never takes the foreground by itself, makes itself
topmost, hooks the mouse or keyboard globally, or opens windows outside its card (see Contributing: the mouse only
after a click).

## Signing

Two signatures, both ed25519 over exact bytes:

- **The publisher signs the package.** `release.json` carries the signature of the zip; the index carries the
  publisher's public key. The registry cannot change a package without the publisher's key.
- **The registry signs the index.** `index.json.sig` is the signature of `index.json`'s bytes by the registry key,
  whose public half is built into Orkestri (and into `tools/registry.mjs`). The app refuses this registry's index when
  the signature does not verify, so the publishers' keys and the hashes in it are vouched for.

## What CI checks

`tools/registry.mjs check`, on every pull request (run from the base branch, so a pull request cannot change the rules
it is checked by) and on every push:

- each publisher file: the key is a 32-byte ed25519 public key, the login a GitHub login;
- each extension: the manifest rules above (its `icon`, each app's `icon` and `agents` included; a controller for
  `orkestri code` ops and for every card; an app with `openFolder` starting on `${folder}`), the folder named after the id,
  `icon.png` a PNG up to 256 KB,
  `release.json` complete and its version the manifest's; the package downloaded, its size and sha256 as pinned, its
  signature verified with the publisher's key; the zip's paths, links and sizes; the manifest in the zip byte for byte
  the one in the folder;
- on a pull request: its author is the publisher's GitHub account; a changed extension's version is newer than the
  last; `index.json` is left alone; the review points above;
- on `main`: `index.json` is exactly the index of the folders, and its signature verifies.

The checker is a small standalone script that mirrors the rules Orkestri applies at install; Orkestri checks every
package again when it installs it.

## Contributing

- Open one pull request per extension (or per publisher registration plus its first extension). Use the account
  named in your publisher file: CI refuses changes to an extension from any other account.
- Keep packages small and self-contained: no telemetry, nothing downloaded at install, no personal data, no machine
  paths. An app that downloads something on its first start says so in its description.
- **The mouse only after a click.** Whatever a package shows in a card gets no mouse input until the person selects
  that card; Orkestri enforces it, a package cannot opt out. Its program must not take the foreground by itself, make
  itself topmost, hook the mouse or keyboard globally, or open windows outside its card. A package that does is taken
  out of the registry.
- A new version: a new zip at a new address, then `node tools/registry.mjs add` again; describe what changed in the
  pull request (and in `CHANGELOG.md` if you keep one).
- Reporting a problem with an extension (it misbehaves, asks for more than it needs): open an issue naming its id and
  version.

Maintainers, after merging: `node tools/registry.mjs index <registry key file>` checks the whole registry, writes
`index.json` and signs it into `index.json.sig`; commit both to `main`.
