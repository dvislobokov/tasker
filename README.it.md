<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  <a href="README.md">English</a> &nbsp;·&nbsp;
  <a href="README.ru.md">Русский</a> &nbsp;·&nbsp;
  <a href="README.es.md">Español</a> &nbsp;·&nbsp;
  <strong>Italiano</strong> &nbsp;·&nbsp;
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  Un gestore di processi nativo per Windows, Linux e macOS, sviluppato con Rust e <a href="https://www.gpui.rs/">GPUI</a>.<br>
  Scopri quale processo scrive sul disco, controlla quanto usa la GPU o apri i registri di un servizio nella stessa finestra.
</p>

<p align="center">
  <strong><a href="#scarica-tasker">Scarica Tasker</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.md#try-the-demo">Demo (RU)</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">Guida (EN)</a> &nbsp;·&nbsp;
  <a href="build.md">Compilazione (EN)</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.it.png"><img src="docs/screenshots/processes.it.png" width="890" alt="Tasker su Windows con i processi di Chrome e Docker raggruppati per applicazione, i processi fissati in alto e il consumo di risorse per PID"></a>
</p>

## Scarica Tasker

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64-Setup.exe">Installer EXE</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64.msi">MSI</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Windows-x86_64.zip">ZIP portatile</a></td>
    <td width="430"><img src="assets/apps/linux.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Linux</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-Linux-x86_64.AppImage">AppImage</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/tasker_0.2.1_amd64.deb">DEB</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/tasker-0.2.1-1.x86_64.rpm">RPM</a></td>
  </tr>
  <tr>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Apple Silicon<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-macOS-arm64.dmg">ARM64 DMG</a></td>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Intel<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v0.2.1/Tasker-macOS-x86_64.dmg">AMD64 DMG</a></td>
  </tr>
</table>

Su Windows scegli l’**installer EXE** per il tuo account oppure il pacchetto **MSI** per tutti gli utenti (richiede i privilegi di amministratore). Per usare Tasker senza installarlo, estrai lo **ZIP** e apri `Tasker.exe`.

[Note di rilascio (EN)](docs/releases/0.2.1.md) · [Installazione (EN)](docs/guide.md#install) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

Somme di controllo SHA-256 · [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v0.2.1/SHA256SUMS.txt)

I pacchetti per Windows sono privi di firma digitale. A partire dalla versione 0.2.0, l’app per macOS e le immagini DMG sono firmate con Developer ID e autenticate da Apple.

## Cosa puoi fare con Tasker

- **[Processi](docs/guide.md#processes)** — Espandi Chrome o Docker per vedere i singoli PID, passa alla vista ad albero per seguire i processi figli e fissa in alto le applicazioni che controlli spesso. [Guarda le icone di editor, browser e strumenti di sviluppo](docs/screenshots/tools.png).
- **[Prestazioni](docs/guide.md#performance)** — Segui l’attività di CPU, memoria, disco, rete e GPU per 1, 5 o 15 minuti. Seleziona un processo per vederne la cronologia.
- **[Servizi](docs/guide.md#services-and-logs)** — Controlla gli eventi recenti e avvia, arresta o riavvia un servizio. Tasker chiede i privilegi di amministratore solo quando servono.
- **[Rete](docs/guide.md#network-and-startup)** — Individua i processi a cui appartengono i socket TCP e UDP e confronta le velocità di trasferimento delle interfacce di rete.
- **[Avvio](docs/guide.md#network-and-startup)** — Verifica quali programmi si avviano all’accesso e attiva o disattiva le voci supportate.
- **[Registri](docs/guide.md#services-and-logs)** — Filtra gli eventi per servizio, gravità o testo ed esporta i risultati in UTF-8.

**[Novità della versione 1.0.0](docs/guide.md#environments)** — Cerca in tutto Tasker con Ctrl/⌘ K, individua i processi che usano un file, controlla le temperature e confronta il traffico. Apri **Ambienti** per Docker e WSL. Su Windows, attiva **Apri Tasker con Ctrl+Maiusc+Esc** nelle **Impostazioni**.

<table>
  <tr>
    <td width="430"><a href="docs/screenshots/disk.png"><img src="docs/screenshots/disk.png" alt="Grafici di lettura e scrittura, processi ordinati per attività, capacità e latenza del disco"></a></td>
    <td width="430"><a href="docs/screenshots/gpu.png"><img src="docs/screenshots/gpu.png" alt="Carico della GPU selezionata, utilizzo per processo e per motore e memoria video occupata"></a></td>
  </tr>
  <tr>
    <td><a href="docs/guide.md#disk"><strong>Disco</strong></a> · Velocità di lettura e scrittura per processo</td>
    <td><a href="docs/guide.md#gpu"><strong>GPU</strong></a> · Passa da una scheda video all’altra</td>
  </tr>
</table>

Le immagini mostrano l’app desktop con dati di esempio. Le metriche disponibili dipendono dal sistema operativo, dal driver e dalle autorizzazioni.

## Aspetto e lingua

Tasker usa il tema del sistema all’avvio e ne segue le modifiche. In **Impostazioni → Tema** scegli **Di sistema**, **Chiaro** o **Scuro**. Tasker ricorda la tua scelta. [Vedi le impostazioni del tema](docs/screenshots/settings.it.png).

All’avvio Tasker usa la lingua del sistema. Sono disponibili inglese, russo, spagnolo, italiano e giapponese. Se Tasker non rileva la lingua o non la supporta, usa l’inglese. Per avviare una singola sessione in italiano, aggiungi `--language it`.

[Scorciatoie da tastiera (EN)](docs/guide.md#keyboard-shortcuts) · [Compila dai sorgenti (EN)](build.md) · [Segnala un problema](https://github.com/dvislobokov/tasker/issues)
