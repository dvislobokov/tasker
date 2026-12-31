<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  <a href="README.md">English</a> &nbsp;·&nbsp;
  <a href="README.ru.md">Русский</a> &nbsp;·&nbsp;
  <strong>Español</strong> &nbsp;·&nbsp;
  <a href="README.it.md">Italiano</a> &nbsp;·&nbsp;
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  Un gestor de tareas nativo para Windows, Linux y macOS, desarrollado con Rust y <a href="https://www.gpui.rs/">GPUI</a>.<br>
  Identifica qué proceso escribe en el disco, consulta su uso de la GPU o abre los registros de un servicio en la misma ventana.
</p>

<p align="center">
  <strong><a href="#descargas">Descargas</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.md#try-the-demo">Demo (RU)</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">Guía (EN)</a> &nbsp;·&nbsp;
  <a href="build.md">Compilación (EN)</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.es.png"><img src="docs/screenshots/processes.es.png" width="890" alt="Tasker en Windows con Chrome y Docker agrupados por aplicación, procesos fijados y consumo de recursos por PID"></a>
</p>

## Descargas

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64-Setup.exe">Instalador EXE</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.msi">MSI</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.zip">ZIP portátil</a></td>
    <td width="430"><img src="assets/apps/linux.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Linux</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Linux-x86_64.AppImage">AppImage</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/tasker_1.0.0_amd64.deb">DEB</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/tasker-1.0.0-1.x86_64.rpm">RPM</a></td>
  </tr>
  <tr>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Apple Silicon<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-macOS-arm64.dmg">ARM64 DMG</a></td>
    <td width="430"><img src="assets/apps/apple.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>macOS</strong> · Intel<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-macOS-x86_64.dmg">AMD64 DMG</a></td>
  </tr>
</table>

En Windows, elige el **instalador EXE** para tu cuenta o el **MSI** para todos los usuarios (requiere permisos de administrador). Para usar Tasker sin instalarlo, descomprime el **ZIP** y abre `Tasker.exe`.

[Notas de la versión (EN)](docs/releases/1.0.0.md) · [Instalación (EN)](docs/guide.md#install) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

Sumas de verificación SHA-256 · [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v1.0.0/SHA256SUMS.txt)

Los paquetes de Windows no tienen firma digital. A partir de la versión 0.2.0, la aplicación para macOS y las imágenes DMG cuentan con firma de Developer ID y notarización de Apple.

## Qué puedes hacer con Tasker

- **[Procesos](docs/guide.md#processes)** — Despliega Chrome o Docker para ver cada PID, cambia a la vista en árbol para identificar procesos secundarios y fija las aplicaciones que consultas a menudo. [Ver iconos de editores, navegadores y herramientas de desarrollo](docs/screenshots/tools.png).
- **[Rendimiento](docs/guide.md#performance)** — Consulta el uso de CPU, memoria, disco, red y GPU durante 1, 5 o 15 minutos. Selecciona un proceso para ver su historial.
- **[Servicios](docs/guide.md#services-and-logs)** — Revisa los últimos eventos e inicia, detén o reinicia un servicio. Tasker solicita permisos de administrador solo cuando hace falta.
- **[Red](docs/guide.md#network-and-startup)** — Identifica qué procesos usan los sockets TCP y UDP y compara las velocidades de transferencia de las interfaces de red.
- **[Inicio](docs/guide.md#network-and-startup)** — Consulta qué aplicaciones se ejecutan al iniciar sesión y activa o desactiva las entradas compatibles.
- **[Registros](docs/guide.md#services-and-logs)** — Filtra los eventos por servicio, gravedad o texto y exporta los resultados en UTF-8.

**[Novedades de 1.0.0](docs/guide.md#environments)** — Busca en todo Tasker con Ctrl/⌘ K, identifica los procesos que usan un archivo, consulta temperaturas y compara el tráfico. Abre **Entornos** para ver Docker y WSL. En Windows, activa **Abrir Tasker con Ctrl+Mayús+Esc** en **Ajustes**.

<table>
  <tr>
    <td width="430"><a href="docs/screenshots/disk.png"><img src="docs/screenshots/disk.png" alt="Gráficos de lectura y escritura, procesos ordenados por actividad, capacidad del disco y latencia"></a></td>
    <td width="430"><a href="docs/screenshots/gpu.png"><img src="docs/screenshots/gpu.png" alt="Carga de la GPU seleccionada, uso por proceso y por motor y consumo de memoria de vídeo"></a></td>
  </tr>
  <tr>
    <td><a href="docs/guide.md#disk"><strong>Disco</strong></a> · Velocidades de lectura y escritura por proceso</td>
    <td><a href="docs/guide.md#gpu"><strong>GPU</strong></a> · Cambia de adaptador gráfico</td>
  </tr>
</table>

Las capturas muestran la aplicación de escritorio con datos de ejemplo. Las métricas disponibles dependen del sistema operativo, el controlador y los permisos.

## Apariencia e idioma

Tasker usa el tema del sistema al iniciarse y se adapta a sus cambios. En **Ajustes → Tema**, elige **Del sistema**, **Claro** u **Oscuro**. Tasker recuerda tu elección. [Ver los ajustes de tema](docs/screenshots/settings.es.png).

Tasker usa el idioma del sistema al iniciarse. Admite inglés, ruso, español, italiano y japonés. Si no puede detectar el idioma o no lo admite, usa el inglés. Para abrir Tasker en español solo durante una sesión, añade `--language es`.

[Atajos de teclado (EN)](docs/guide.md#keyboard-shortcuts) · [Compilar desde el código fuente (EN)](build.md) · [Informar de un problema](https://github.com/dvislobokov/tasker/issues)
