<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  <a href="README.md">English</a> &nbsp;·&nbsp;
  <strong>Русский</strong> &nbsp;·&nbsp;
  <a href="README.es.md">Español</a> &nbsp;·&nbsp;
  <a href="README.it.md">Italiano</a> &nbsp;·&nbsp;
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  Нативный диспетчер задач для Windows, Linux и macOS на Rust и <a href="https://www.gpui.rs/">GPUI</a>.<br>
  В одном окне можно найти процесс, который пишет на диск, проверить нагрузку на видеокарту и открыть журнал службы.
</p>

<p align="center">
  <strong><a href="#скачать">Скачать</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.ru.md#демо">Демо</a> &nbsp;·&nbsp;
  <a href="docs/guide.ru.md">Руководство</a> &nbsp;·&nbsp;
  <a href="build.md">Сборка</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.ru.png"><img src="docs/screenshots/processes.ru.png" width="890" alt="Tasker в Windows с группами процессов Chrome и Docker, закреплёнными приложениями и расходом ресурсов по PID"></a>
</p>

## Скачать

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64-Setup.exe">Установщик EXE</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.msi">MSI</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.zip">Переносимый ZIP</a></td>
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

Для своей учётной записи Windows выберите **установщик EXE**. Для всех пользователей подойдёт **MSI** с правами администратора. Для запуска без установки распакуйте **ZIP** и откройте `Tasker.exe`.

[Что нового](docs/releases/1.0.0.md) · [Установка](docs/guide.ru.md#быстрый-запуск) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

Контрольные суммы SHA-256 · [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v1.0.0/SHA256SUMS.txt)

У пакетов Windows нет цифровой подписи. Начиная с версии 0.2.0, приложение для macOS и образы DMG подписаны сертификатом Developer ID и прошли нотарификацию Apple.

## Возможности Tasker

- **[Процессы](docs/guide.ru.md#дерево-процессов)** — Раскройте группу Chrome или Docker, чтобы увидеть отдельные PID. Переключитесь на дерево родительских и дочерних процессов или закрепите нужные приложения. [Значки редакторов, браузеров и инструментов разработки](docs/screenshots/tools.png).
- **[Производительность](docs/guide.ru.md#работа-с-приложением)** — Следите за нагрузкой на процессор, память, диск, сеть и видеокарту за 1, 5 или 15 минут. Выберите процесс, чтобы посмотреть его историю.
- **[Службы](docs/guide.ru.md#работа-с-приложением)** — Просмотрите последние события, запустите, остановите или перезапустите службу. Tasker запросит права администратора, если они понадобятся.
- **[Сеть](docs/guide.ru.md#работа-с-приложением)** — Узнайте, каким процессам принадлежат сокеты TCP и UDP, и сравните скорость передачи данных по сетевым интерфейсам.
- **[Автозагрузка](docs/guide.ru.md#работа-с-приложением)** — Проверьте, какие программы запускаются при входе в систему. Доступные для изменения записи можно включать и отключать.
- **[Журнал](docs/guide.ru.md#работа-с-приложением)** — Отфильтруйте события по службе, уровню или тексту и сохраните выборку в UTF-8.

**[Что нового в 1.0.0](docs/guide.ru.md#окружения)** — Нажмите Ctrl/⌘ K для поиска по всему Tasker, найдите процессы с открытым файлом, проверьте температуры и сравните трафик. В **Окружениях** доступны Docker и WSL. В Windows через **Настройки** можно назначить Ctrl+Shift+Esc для вызова Tasker.

<table>
  <tr>
    <td width="430"><a href="docs/screenshots/disk.png"><img src="docs/screenshots/disk.png" alt="Графики чтения и записи, список процессов, ёмкость диска и задержка операций"></a></td>
    <td width="430"><a href="docs/screenshots/gpu.png"><img src="docs/screenshots/gpu.png" alt="Нагрузка на выбранную видеокарту по процессам и блокам, расход видеопамяти"></a></td>
  </tr>
  <tr>
    <td><a href="docs/guide.ru.md#диск"><strong>Диск</strong></a> · Скорость чтения и записи по процессам</td>
    <td><a href="docs/guide.ru.md#gpu"><strong>Видеокарта</strong></a> · Переключение между адаптерами</td>
  </tr>
</table>

На снимках показана настольная версия с демонстрационными данными. Доступность показателей зависит от ОС, драйвера и прав пользователя.

## Оформление и язык

Tasker определяет тему системы при запуске и следит за её изменениями. В разделе [**Настройки → Тема оформления**](docs/guide.ru.md#тема-оформления) выберите **Как в системе**, **Светлая** или **Тёмная**. Tasker запомнит ваш выбор. [Посмотреть выбор темы](docs/screenshots/settings.ru.png).

Tasker выбирает язык системы при запуске. Поддерживаются английский, русский, испанский, итальянский и японский. Если язык неизвестен или не поддерживается, Tasker откроется на английском. Для одного запуска на русском укажите `--language ru`.

[Сочетания клавиш](docs/guide.ru.md#сочетания-клавиш) · [Сборка из исходников](build.md) · [Сообщить об ошибке](https://github.com/dvislobokov/tasker/issues)
