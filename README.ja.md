<h1 align="center"><img src="assets/apps/tasker.png" width="44" height="44" alt="" align="absmiddle"> Tasker</h1>

<p align="center">
  <a href="README.md">English</a> &nbsp;·&nbsp;
  <a href="README.ru.md">Русский</a> &nbsp;·&nbsp;
  <a href="README.es.md">Español</a> &nbsp;·&nbsp;
  <a href="README.it.md">Italiano</a> &nbsp;·&nbsp;
  <strong>日本語</strong>
</p>

<p align="center">
  Rust と <a href="https://www.gpui.rs/">GPUI</a> で開発した、Windows、Linux、macOS 対応のネイティブタスクマネージャーです。<br>
  ディスクに書き込んでいるプロセスの特定、GPU 使用率の確認、サービスのログの閲覧を、ひとつのウィンドウで行えます。
</p>

<p align="center">
  <strong><a href="#ダウンロード">ダウンロード</a></strong> &nbsp;·&nbsp;
  <a href="docs/guide.md#try-the-demo">デモ（ロシア語）</a> &nbsp;·&nbsp;
  <a href="docs/guide.md">ガイド（英語）</a> &nbsp;·&nbsp;
  <a href="build.md">ビルド（英語）</a>
</p>

<p align="center">
  <a href="docs/screenshots/processes.ja.png"><img src="docs/screenshots/processes.ja.png" width="890" alt="Windows 版 Tasker のプロセス一覧。Chrome と Docker のグループ、ピン留めしたプロセス、PID ごとのリソース使用状況を表示"></a>
</p>

## ダウンロード

<table>
  <tr>
    <td width="430"><img src="assets/apps/windows.png" width="24" height="24" alt="" align="absmiddle">&nbsp;&nbsp;<strong>Windows</strong> · AMD64<br><br>
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64-Setup.exe">セットアップ EXE</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.msi">MSI</a> &nbsp;·&nbsp;
      <a href="https://github.com/dvislobokov/tasker/releases/download/v1.0.0/Tasker-Windows-x86_64.zip">ポータブル ZIP</a></td>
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

Windows で自分のアカウントだけにインストールする場合は **セットアップ EXE**、すべてのユーザーにインストールする場合は **MSI**（管理者権限が必要）を選んでください。インストールせずに使うには、**ZIP** を展開して `Tasker.exe` を開きます。

[リリースノート（英語）](docs/releases/1.0.0.md) · [インストール手順（英語）](docs/guide.md#install) · [GitHub Actions](https://github.com/dvislobokov/tasker/actions/workflows/build.yml)

SHA-256 チェックサム · [SHA256SUMS.txt](https://github.com/dvislobokov/tasker/releases/download/v1.0.0/SHA256SUMS.txt)

Windows 版にはデジタル署名がありません。バージョン 0.2.0 以降、macOS 版のアプリと DMG は Developer ID で署名され、Apple の公証を受けています。

## Tasker の主な機能

- **[プロセス](docs/guide.md#processes)**　Chrome や Docker のグループを展開すると、個々の PID を確認できます。ツリー表示で親子関係を調べたり、よく見るアプリをピン留めしたりできます。 [エディター、ブラウザー、開発ツールのアイコンを見る](docs/screenshots/tools.png)。
- **[パフォーマンス](docs/guide.md#performance)**　CPU、メモリ、ディスク、ネットワーク、GPU の使用状況を直近 1 分、5 分、15 分のグラフで確認できます。プロセスを選ぶと、その履歴が表示されます。
- **[サービス](docs/guide.md#services-and-logs)**　直近のイベントを確認して、サービスを開始、停止、再起動できます。必要な場合のみ、管理者の承認を求める画面が表示されます。
- **[ネットワーク](docs/guide.md#network-and-startup)**　TCP と UDP のソケットを使用するプロセスを特定し、ネットワークインターフェイスごとの転送速度を比較できます。
- **[スタートアップ](docs/guide.md#network-and-startup)**　ログイン時に起動するアプリを確認し、変更可能な項目を有効または無効にできます。
- **[ログ](docs/guide.md#services-and-logs)**　サービス、重大度、テキストでイベントを絞り込み、結果を UTF-8 で保存できます。

**[1.0.0 の新機能](docs/guide.md#environments)** — Ctrl/⌘ K での全体検索、ファイルを使用中のプロセスの特定、温度の確認、通信量の比較ができます。**環境**では Docker と WSL を表示できます。Windows では**設定**で Ctrl+Shift+Esc を押すと Tasker が開くように変更できます。

<table>
  <tr>
    <td width="430"><a href="docs/screenshots/disk.png"><img src="docs/screenshots/disk.png" alt="ディスクの読み取りと書き込みのグラフ、プロセスの順位、容量、遅延"></a></td>
    <td width="430"><a href="docs/screenshots/gpu.png"><img src="docs/screenshots/gpu.png" alt="選択した GPU の負荷、プロセス別とエンジン別の使用率、ビデオメモリの使用量"></a></td>
  </tr>
  <tr>
    <td><a href="docs/guide.md#disk"><strong>ディスク</strong></a> · プロセスごとの読み取りと書き込みの速度</td>
    <td><a href="docs/guide.md#gpu"><strong>GPU</strong></a> · グラフィックスアダプターの切り替え</td>
  </tr>
</table>

スクリーンショットはデスクトップアプリにサンプルデータを表示したものです。取得できる情報は OS、ドライバー、アクセス権限によって異なります。

## テーマと表示言語

Tasker は、起動時にシステムのテーマを確認し、起動後の変更にも追従します。**設定 → テーマ** で **システムに合わせる**、**ライト**、**ダーク** から選べます。選択した設定は次回の起動時にも適用されます。 [テーマ設定のプレビュー](docs/screenshots/settings.ja.png)。

Tasker は起動時にシステムの言語を確認します。英語、ロシア語、スペイン語、イタリア語、日本語に対応しています。言語を検出できない場合や未対応の言語の場合は、英語で表示します。今回だけ日本語で起動するには `--language ja` を指定してください。

[キーボードショートカット（英語）](docs/guide.md#keyboard-shortcuts) · [ソースからビルド（英語）](build.md) · [問題を報告](https://github.com/dvislobokov/tasker/issues)
