//! Exact application aliases shared by processes, pins and startup items.
//! The catalog compiles to a string match. No filesystem lookup is needed to draw a row.

type Identity = (&'static str, &'static str);

macro_rules! catalog {
    ($($icon:literal, $label:literal => $($alias:literal)|+;)+) => {
        #[deny(unreachable_patterns)]
        fn lookup(name: &str) -> Option<Identity> {
            match name {
                $($($alias)|+ => Some(($label, $icon)),)+
                _ => None,
            }
        }

        #[cfg(test)]
        const CATALOG: &[(&str, &str, &[&str])] = &[
            $(($icon, $label, &[$($alias),+]),)+
        ];
    };
}

// asset stem, display name, exact executable and launcher names
catalog! {
    // Web browsers
    "chrome", "Google Chrome" => "chrome" | "google chrome" | "google-chrome" | "google-chrome-stable" | "com.google.chrome";
    "edge", "Microsoft Edge" => "msedge" | "microsoft edge" | "microsoft-edge" | "microsoft-edge-stable" | "microsoft-edge-beta" | "com.microsoft.edge";
    "edge", "Microsoft Edge WebView2" => "msedgewebview2" | "microsoft edge webview2";
    "firefox", "Firefox" => "firefox" | "firefox-bin" | "firefox-esr" | "org.mozilla.firefox" | "firefox-esr-bin";
    "brave", "Brave" => "brave" | "brave-browser" | "brave-browser-stable" | "brave browser" | "com.brave.browser" | "brave-browser-beta";
    "opera", "Opera" => "opera" | "opera-stable" | "opera_beta";
    "operagx", "Opera GX" => "opera gx" | "opera-gx" | "opera_gx";
    "vivaldi", "Vivaldi" => "vivaldi" | "vivaldi-bin" | "vivaldi-stable";
    "safari", "Safari" => "safari" | "safari technology preview";
    "arc", "Arc" => "arc" | "the browser company.arc" | "arc browser";
    "tor", "Tor Browser" => "tor browser" | "tor-browser" | "tor-browser-launcher" | "torbrowser";
    "zen", "Zen Browser" => "zen" | "zen-browser" | "zen browser" | "zen-bin";
    "librewolf", "LibreWolf" => "librewolf" | "librewolf-bin";

    "chromium", "Chromium" => "chromium-browser" | "chromium-bin" | "chromium-freeworld" | "ungoogled-chromium" | "org.chromium.chromium" | "com.github.eloston.ungoogledchromium" | "chromium";
    "yandex", "Yandex Browser" => "yandex" | "yandexbrowser" | "yandex-browser" | "yandex-browser-beta" | "yandex-browser-stable" | "yandex browser beta" | "ru.yandex.browser" | "Яндекс Браузер" | "Яндекс.Браузер" | "yandex browser";
    "midori", "Midori" => "midori-browser" | "org.midori_browser.midori" | "midori";
    "palemoon", "Pale Moon" => "palemoon" | "palemoon-bin" | "pale moon";
    "seamonkey", "SeaMonkey" => "seamonkey-bin" | "org.mozilla.seamonkey" | "seamonkey";
    "falkon", "Falkon" => "org.kde.falkon" | "falkon";
    "qutebrowser", "qutebrowser" => "org.qutebrowser.qutebrowser" | "qutebrowser";
    "maxthon", "Maxthon" => "mx5" | "maxthon browser" | "maxthon";
    "duckduckgo", "DuckDuckGo" => "duckduckgo browser" | "com.duckduckgo.macos.browser" | "duckduckgo";
    "floorp", "Floorp" => "floorp-bin" | "one.ablaze.floorp" | "floorp";
    "helium", "Helium Browser" => "helium" | "helium-browser" | "net.imput.helium" | "helium browser";
    "mullvadbrowser", "Mullvad Browser" => "mullvad-browser" | "mullvadbrowser" | "mullvad-browser-launcher" | "mullvad browser";
    "ucbrowser", "UC Browser" => "ucbrowser" | "ucweb" | "uc browser";
    "ffdev", "Firefox Developer Edition" => "firefox-developer-edition" | "firefox-developer" | "firefoxdev" | "firefox-devedition" | "firefox developer edition";
    "ffnightly", "Firefox Nightly" => "firefox-nightly" | "firefox-nightly-bin" | "org.mozilla.firefoxnightly" | "firefox nightly";
    "chromecanary", "Google Chrome Canary" => "chrome-canary" | "google-chrome-canary" | "google chrome canary";
    "chromebeta", "Google Chrome Beta" => "google-chrome-beta" | "chrome-beta" | "google chrome beta";
    "chromedev", "Google Chrome Dev" => "google-chrome-unstable" | "google-chrome-dev" | "chrome-dev" | "google chrome dev";
    "edgedev", "Microsoft Edge Dev" => "microsoft-edge-dev" | "msedge-dev" | "microsoft edge dev";
    "bravenightly", "Brave Nightly" => "brave-browser-nightly" | "brave browser nightly" | "brave-nightly" | "brave nightly";
    "vivaldisnapshot", "Vivaldi Snapshot" => "vivaldi-snapshot" | "vivaldi snapshot";
    "operadev", "Opera Developer" => "opera-developer" | "opera_developer" | "opera developer";

    // Communication and productivity
    "telegram", "Telegram Desktop" => "telegram" | "telegram-desktop" | "telegram desktop" | "telegram-deskto" | "org.telegram.desktop" | "org.telegram.telegramdesktop";
    "slack", "Slack" => "slack" | "com.slack.slack";
    "discord", "Discord" => "discord" | "discordptb" | "discordcanary" | "discorddevelopment" | "com.discordapp.discord";
    "zoom", "Zoom" => "zoom" | "zoom.us" | "zoom workplace" | "zoom workplace client";
    "teams", "Microsoft Teams" => "teams" | "ms-teams" | "msteams" | "microsoft teams" | "microsoft teams classic" | "teams-for-linux";
    "whatsapp", "WhatsApp" => "whatsapp" | "whatsapp.root" | "whatsapp desktop" | "whatsappdesktop";
    "signal", "Signal" => "signal" | "signal-desktop" | "signal-desktop-beta" | "signal beta";
    "skype", "Skype" => "skype" | "skypeforlinux";
    "viber", "Viber" => "viber" | "viberpc";
    "element", "Element" => "element" | "element-desktop";
    "thunderbird", "Thunderbird" => "thunderbird" | "thunderbird-bin" | "thunderbird-esr";
    "word", "Microsoft Word" => "winword" | "microsoft word";
    "excel", "Microsoft Excel" => "excel" | "microsoft excel";
    "powerpoint", "Microsoft PowerPoint" => "powerpnt" | "microsoft powerpoint";
    "outlook", "Microsoft Outlook" => "outlook" | "olk" | "microsoft outlook";
    "onenote", "Microsoft OneNote" => "onenote" | "onenoteim" | "microsoft onenote";
    "access", "Microsoft Access" => "msaccess" | "microsoft access";
    "office", "Microsoft 365" => "officeapp" | "microsoft 365" | "microsoft office";
    "libreoffice", "LibreOffice" => "soffice" | "soffice.bin" | "libreoffice" | "oosplash";
    "onlyoffice", "ONLYOFFICE" => "desktopeditors" | "onlyoffice-desktopeditors" | "onlyoffice";
    "notion", "Notion" => "notion" | "notion-app" | "notion-enhanced";
    "obsidian", "Obsidian" => "obsidian" | "obsidian.appimage";
    "zotero", "Zotero" => "zotero" | "zotero-bin";
    "onedrive", "Microsoft OneDrive" => "onedrive" | "microsoft onedrive";
    "drive", "Google Drive" => "googledrivefs" | "google drive" | "googledrivesync";
    "dropbox", "Dropbox" => "dropbox" | "dropboxd";
    "syncthing", "Syncthing" => "syncthing" | "syncthingtray";
    "nextcloud", "Nextcloud" => "nextcloud" | "nextcloud desktop";

    // Editors, IDEs and developer tools
    "code", "Visual Studio Code" => "code" | "visual studio code" | "code - insiders" | "code-insiders" | "code - oss" | "code-oss" | "code-insiders-bin" | "com.visualstudio.code" | "com.microsoft.vscode";
    "codium", "VSCodium" => "codium" | "vscodium" | "codium-insiders" | "com.vscodium.codium";
    "visualstudio", "Visual Studio" => "devenv" | "visual studio" | "visual studio for mac";
    "idea", "IntelliJ IDEA" => "idea64" | "idea" | "intellij idea" | "intellij idea ce" | "idea.sh";
    "rustrover", "RustRover" => "rustrover64" | "rustrover" | "rustrover.sh";
    "goland", "GoLand" => "goland" | "goland64" | "goland.sh";
    "pycharm", "PyCharm" => "pycharm" | "pycharm64" | "pycharm.sh" | "pycharm ce";
    "webstorm", "WebStorm" => "webstorm" | "webstorm64" | "webstorm.sh";
    "phpstorm", "PhpStorm" => "phpstorm" | "phpstorm64" | "phpstorm.sh";
    "rider", "Rider" => "rider" | "rider64" | "jetbrains rider" | "rider.sh";
    "clion", "CLion" => "clion" | "clion64" | "clion.sh";
    "rubymine", "RubyMine" => "rubymine" | "rubymine64" | "rubymine.sh";
    "datagrip", "DataGrip" => "datagrip" | "datagrip64" | "datagrip.sh";
    "jetbrains", "JetBrains Toolbox" => "jetbrains-toolbox" | "jetbrains toolbox" | "jetbrains_toolbox" | "jetbrains-toolb";
    "androidstudio", "Android Studio" => "studio64" | "android studio" | "android-studio" | "studio.sh";
    "sublime", "Sublime Text" => "sublime_text" | "sublime text" | "subl";
    "notepadpp", "Notepad++" => "notepad++";
    "neovim", "Neovim" => "nvim" | "nvim-qt" | "neovim";
    "vim", "Vim" => "vim" | "gvim" | "macvim" | "vim.basic";
    "emacs", "Emacs" => "emacs" | "emacsclient";
    "cursor", "Cursor" => "cursor" | "cursor-bin" | "cursor.appimage";
    "zed", "Zed" => "zed" | "zed-editor" | "zed-preview" | "zed editor" | "dev.zed.zed" | "dev.zed.zed-preview";
    "codex", "Codex" => "codex" | "codex-cli" | "codex-x86_64-pc-windows-msvc" | "codex-aarch64-apple-darwin" | "codex-x86_64-unknown-linux-musl";
    "openai", "ChatGPT" => "chatgpt" | "chatgpt desktop" | "com.openai.chat";
    "claude", "Claude" => "claude" | "claude desktop" | "com.anthropic.claudefordesktop";
    "ollama", "Ollama" => "ollama" | "ollama app" | "ollama_llama_server";
    "lmstudio", "LM Studio" => "lm studio" | "lm-studio" | "lmstudio";
    "git", "Git" => "git" | "git-gui" | "gitk" | "git-remote-https" | "git-remote-http" | "git-upload-pack" | "git-receive-pack" | "git-credential-manager" | "git-credential-manager-core";
    "github", "GitHub Desktop" => "githubdesktop" | "github desktop" | "github-desktop";
    "github", "GitHub CLI" => "gh" | "github cli";
    "gitkraken", "GitKraken" => "gitkraken" | "gitkraken desktop";
    "sourcetree", "Sourcetree" => "sourcetree" | "source tree";
    "postman", "Postman" => "postman" | "postman agent";
    "insomnia", "Insomnia" => "insomnia";
    "dbeaver", "DBeaver" => "dbeaver" | "dbeaver-ce" | "dbeaver-ee";
    "powershell", "Windows PowerShell" => "powershell" | "powershell_ise" | "windows powershell";
    "powershell", "PowerShell" => "pwsh" | "pwsh-preview";
    "terminal", "Windows Terminal" => "windowsterminal" | "windows terminal" | "windowsterminalpreview";
    "iterm", "iTerm2" => "iterm2" | "iterm";
    "alacritty", "Alacritty" => "alacritty";
    "wezterm", "WezTerm" => "wezterm" | "wezterm-gui";
    "ghostty", "Ghostty" => "ghostty";

    // Languages, services and databases
    "node", "node" => "node" | "nodejs";
    "rust", "rust-analyzer" => "rust-analyzer";
    "rust", "rustc" => "rustc";
    "cargo", "cargo" => "cargo";
    "rust", "rustup" => "rustup";
    "rust", "Clippy" => "cargo-clippy" | "clippy-driver" | "clippy";
    "rust", "rustfmt" => "rustfmt" | "cargo-fmt";
    "rust", "rustdoc" => "rustdoc";
    "python", "Python" => "python" | "python3" | "pythonw" | "python3w";
    "go", "go" => "go";
    "java", "Java" => "java" | "javaw" | "javaws";
    "dotnet", ".NET" => "dotnet" | ".net";
    "ruby", "Ruby" => "ruby" | "rubyw";
    "php", "PHP" => "php" | "php-fpm" | "php-cgi";
    "deno", "Deno" => "deno";
    "bun", "Bun" => "bun" | "bunx";
    "npm", "npm" => "npm" | "npx";
    "yarn", "Yarn" => "yarn" | "yarnpkg";
    "pnpm", "pnpm" => "pnpm";
    "postgres", "postgres" => "postgres" | "postgresql" | "postmaster";
    "postgres", "pgAdmin 4" => "pgadmin4" | "pgadmin4-bin" | "pgadmin 4";
    "mysql", "MySQL" => "mysqld" | "mysql" | "mysqld_safe" | "mysql workbench" | "mysqlworkbench";
    "mariadb", "MariaDB" => "mariadb" | "mariadbd";
    "mongo", "MongoDB" => "mongod" | "mongos" | "mongosh" | "mongodb compass" | "mongodbcompass" | "mongodb";
    "sqlserver", "SQL Server" => "sqlservr" | "microsoft sql server" | "sql server";
    "nginx", "nginx" => "nginx";
    "redis", "Redis" => "redis-server" | "redis" | "redis-cli";
    "apache", "Apache HTTP Server" => "apache2" | "httpd" | "apache http server";
    "elastic", "Elasticsearch" => "elasticsearch";
    "grafana", "Grafana" => "grafana" | "grafana-server";
    "prometheus", "Prometheus" => "prometheus";
    "podman", "Podman" => "podman" | "podman desktop" | "podman-desktop";
    "kubernetes", "kubectl" => "kubectl";
    "kubernetes", "kubelet" => "kubelet";
    "kubernetes", "kube-apiserver" => "kube-apiserver";
    "virtualbox", "VirtualBox" => "virtualbox" | "virtualboxvm" | "vboxheadless" | "vboxsvc";
    "vmware", "VMware" => "vmware" | "vmware-vmx" | "vmware fusion" | "vmplayer";

    // Creative software, music and games
    "figma", "Figma" => "figma" | "figma_linux" | "figma-linux";
    "spotify", "Spotify" => "spotify" | "spotify-launcher";
    "vlc", "VLC" => "vlc" | "vlc media player";
    "mpv", "mpv" => "mpv" | "mpv.net";
    "obs", "OBS Studio" => "obs" | "obs64" | "obs32" | "obs-studio" | "obs studio";
    "plex", "Plex" => "plex" | "plex media server" | "plexmediaplayer";
    "jellyfin", "Jellyfin" => "jellyfin" | "jellyfinmediaplayer";
    "audacity", "Audacity" => "audacity";
    "blender", "Blender" => "blender" | "blender-launcher";
    "gimp", "GIMP" => "gimp" | "gimp-2.10" | "gimp-3.0";
    "inkscape", "Inkscape" => "inkscape";
    "krita", "Krita" => "krita";
    "photoshop", "Adobe Photoshop" => "photoshop" | "adobe photoshop";
    "illustrator", "Adobe Illustrator" => "illustrator" | "adobe illustrator";
    "premiere", "Adobe Premiere Pro" => "adobe premiere pro" | "adobe premiere";
    "effects", "Adobe After Effects" => "afterfx" | "adobe after effects";
    "lightroom", "Adobe Lightroom" => "lightroom" | "adobe lightroom" | "lightroom classic";
    "acrobat", "Adobe Acrobat" => "acrobat" | "acrord32" | "adobe acrobat" | "adobe acrobat reader";
    "creativecloud", "Creative Cloud" => "creative cloud" | "creativecloud";
    "resolve", "DaVinci Resolve" => "resolve" | "davinci resolve";
    "steam", "Steam" => "steam" | "steam_osx" | "steam.sh";
    "steam", "Steam Client WebHelper" => "steamwebhelper" | "steam client webhelper";
    "epic", "Epic Games Launcher" => "epicgameslauncher" | "epicgameslauncher-win64-shipping" | "epicwebhelper" | "epic games launcher";
    "battlenet", "Battle.net" => "battle.net" | "battle.net launcher" | "battle.net helper";
    "gog", "GOG Galaxy" => "galaxyclient" | "galaxyclient helper" | "gog galaxy";
    "riot", "Riot Client" => "riotclientservices" | "riotclientux" | "riotclientuxrender" | "riot client";
    "minecraft", "Minecraft Launcher" => "minecraftlauncher" | "minecraft launcher" | "minecraft-launcher";
    "roblox", "Roblox" => "robloxplayerbeta" | "robloxplayer" | "roblox";
    "unity", "Unity" => "unity" | "unity hub" | "unityhub" | "unity hub beta" | "com.unity.unityhub";
    "unity", "Unity Shader Compiler" => "unityshadercompiler" | "unity shader compiler";
    "unity", "Unity Package Manager" => "unitypackagemanager" | "unity package manager";
    "unity", "Unity Licensing Client" => "unity.licensing.client" | "unity licensing client";
    "unity", "Unity Crash Handler" => "unitycrashhandler64" | "unitycrashhandler32" | "unity crash handler";
    "unreal", "Unreal Engine" => "unrealeditor" | "ue4editor" | "unrealfrontend" | "unreal engine" | "unrealeditor-cmd" | "ue4editor-cmd" | "unreal editor";
    "unreal", "Unreal Build Tool" => "unrealbuildtool" | "unreal build tool";
    "unreal", "Unreal Shader Compiler" => "shadercompileworker" | "unreal shader compiler";
    "unreal", "Unreal Lightmass" => "unreallightmass" | "unreal lightmass";
    "godot", "Godot" => "godot" | "godot4" | "godot engine" | "godot3" | "godot-mono" | "godot4-mono" | "org.godotengine.godot" | "org.godotengine.godotsharp";

    // Utilities and networking
    "linux", "Windows Subsystem for Linux" => "wsl" | "wslhost" | "wslservice" | "wslrelay" | "wslg" | "windows subsystem for linux";
    "ubuntu", "Ubuntu" => "ubuntu" | "ubuntu1804" | "ubuntu2004" | "ubuntu2204" | "ubuntu2404" | "ubuntu2604" | "ubuntu-wsl";
    "apple", "Apple Software Update" => "apple software update" | "applesoftwareupdate" | "softwareupdated";
    "apple", "Apple Mobile Device Service" => "applemobiledeviceservice" | "apple mobile device service";
    "windows", "Windows Update" => "windows update" | "wuauclt" | "windowsupdatebox" | "windowsupdateassistant";
    "windows", "Windows Installer" => "msiexec" | "windows installer";
    "bitwarden", "Bitwarden" => "bitwarden" | "bitwarden-desktop";
    "onepassword", "1Password" => "1password" | "1password-browser-support";
    "keepassxc", "KeePassXC" => "keepassxc";
    "tailscale", "Tailscale" => "tailscale" | "tailscaled" | "tailscale-ipn";
    "wireguard", "WireGuard" => "wireguard" | "wireguard-go";
    "openvpn", "OpenVPN" => "openvpn" | "openvpn-gui" | "openvpnconnect" | "openvpn connect";
    "protonvpn", "Proton VPN" => "protonvpn" | "protonvpn-app" | "protonvpnservice" | "proton vpn";
    "anydesk", "AnyDesk" => "anydesk";
    "teamviewer", "TeamViewer" => "teamviewer" | "teamviewer_service" | "teamviewerd";
    "rustdesk", "RustDesk" => "rustdesk";
    "qbittorrent", "qBittorrent" => "qbittorrent" | "qbittorrent-nox";
    "filezilla", "FileZilla" => "filezilla";
    "sevenzip", "7-Zip" => "7z" | "7za" | "7zz" | "7zg" | "7zfm" | "7-zip";
    "nvidia", "NVIDIA App" => "nvidia app" | "nvidia geforce experience";
    "nvidia", "NVIDIA Overlay" => "nvidia overlay";
    "nvidia", "NVIDIA Share" => "nvidia share";
    "nvidia", "NVIDIA Web Helper" => "nvidia web helper";
    "tasker", "Tasker" => "tasker";

    // Editors, IDEs and notebooks
    "windsurf", "Windsurf" => "windsurf-next" | "windsurf - next" | "windsurf editor" | "com.codeium.windsurf" | "windsurf";
    "antigravity", "Antigravity" => "google antigravity" | "antigravity-bin" | "antigravity";
    "helix", "Helix" => "hx" | "helix-editor" | "com.helix_editor.helix" | "helix";
    "lapce", "Lapce" => "lapce-proxy" | "dev.lapce.lapce" | "lapce";
    "kate", "Kate" => "org.kde.kate" | "kate";
    "nano", "GNU nano" => "nano" | "rnano" | "gnu nano";
    "atom", "Atom" => "atom-beta" | "atom-nightly" | "atom-bin" | "atom";
    "brackets", "Brackets" => "io.brackets.brackets" | "brackets";
    "eclipse", "Eclipse" => "eclipsec" | "eclipse ide" | "eclipse-jee" | "org.eclipse.java" | "org.eclipse.cpp" | "eclipse";
    "netbeans", "Apache NetBeans" => "netbeans" | "netbeans64" | "netbeans32" | "org.apache.netbeans" | "apache netbeans";
    "codeblocks", "Code::Blocks" => "codeblocks" | "codeblocks-20.03" | "org.codeblocks.codeblocks" | "code::blocks";
    "arduino", "Arduino IDE" => "arduino" | "arduino-ide" | "arduino_debug" | "cc.arduino.ide2" | "arduino ide";
    "arduino", "Arduino CLI" => "arduino-cli" | "arduino cli";
    "processing", "Processing" => "processing-java" | "org.processing.processingide" | "processing";
    "qt", "Qt Creator" => "qtcreator" | "qtcreatorc" | "org.qtproject.qtcreator" | "qt creator";
    "qt", "Qt Designer" => "designer-qt5" | "designer-qt6" | "qt designer";
    "delphi", "Delphi" => "delphi32" | "dcc32" | "dcc64" | "delphi";
    "radstudio", "RAD Studio" => "bds" | "rad studio";
    "lazarus", "Lazarus" => "startlazarus" | "lazbuild" | "lazarus";
    "dataspell", "DataSpell" => "dataspell64" | "dataspell.sh" | "dataspell";
    "appcode", "AppCode" => "appcode64" | "appcode.sh" | "appcode";
    "resharper", "ReSharper" => "resharperhost" | "resharperhost64" | "jetbrains.resharper.host" | "resharper";
    "xcode", "Xcode" => "com.apple.dt.xcode" | "xcodebuild" | "xcode-beta" | "xcode";
    "jupyter", "Jupyter" => "jupyter-notebook" | "jupyter-kernel" | "jupyter-server" | "jupyter-noteboo" | "jupyter";
    "jupyter", "JupyterLab" => "jupyter-lab" | "jupyterlab desktop" | "jupyterlab";
    "anaconda", "Anaconda Navigator" => "anaconda-navigator" | "anaconda-naviga" | "anaconda navigator";
    "conda", "conda" => "conda-env" | "_conda" | "conda";
    "octave", "GNU Octave" => "octave" | "octave-cli" | "octave-gui" | "org.octave.octave" | "gnu octave";
    "matlab", "MATLAB" => "matlabwindow" | "matlabhelper" | "matlab";
    "rstudio", "RStudio" => "rstudio-bin" | "rsession" | "rstudio-server" | "rserver" | "org.rstudio.rstudio" | "rstudio";
    "typst", "Typst" => "typst-lsp" | "typst";
    "latex", "LaTeX" => "pdflatex" | "xelatex" | "lualatex" | "latexmk" | "latex";
    "qgis", "QGIS" => "qgis-bin" | "qgis-ltr-bin" | "org.qgis.qgis" | "qgis";
    "replit", "Replit" => "replit desktop" | "replit";
    "electron", "Electron" => "electron-bin" | "electron-nightly" | "electron-beta" | "electron";
    "electronfiddle", "Electron Fiddle" => "electron-fiddle" | "electron fiddle";
    "tauri", "Tauri" => "cargo-tauri" | "tauri-cli" | "tauri";

    // Developer assistants and local models
    "opencode", "OpenCode" => "opencode-desktop" | "opencode desktop" | "opencode-cli" | "ai.opencode.desktop" | "opencode";
    "aider", "Aider" => "aider-chat" | "aider";
    "copilot", "GitHub Copilot" => "copilot" | "github-copilot" | "github-copilot-cli" | "copilot-language-server" | "githubcopilot" | "github copilot";
    "gemini", "Gemini CLI" => "gemini" | "gemini-cli" | "gemini cli";
    "claudecode", "Claude Code" => "claude-code" | "claude-code-cli" | "claude code";
    "cline", "Cline" => "cline-core" | "cline-host" | "cline-cli" | "cline";
    "qwen", "Qwen Code" => "qwen" | "qwen-code" | "qwen code";
    "mistral", "Mistral Vibe" => "mistral-vibe" | "mistral vibe";
    "perplexity", "Perplexity" => "perplexity ai" | "ai.perplexity.mac" | "perplexity";
    "huggingface", "Hugging Face CLI" => "huggingface-cli" | "hugging face cli";
    "openclaw", "OpenClaw" => "openclaw-gateway" | "openclaw-desktop" | "openclaw";
    "hermesagent", "Hermes Agent" => "hermes-agent" | "hermes agent";
    "n8n", "n8n" => "n8n-desktop" | "n8n";

    // Source control and CI
    "gitea", "Gitea" => "gitea-web" | "gitea-migrate" | "gitea";
    "forgejo", "Forgejo" => "forgejo-runner" | "forgejo";
    "gitlab", "GitLab Runner" => "gitlab-runner" | "gitlab-runner-helper" | "gitlab runner";
    "gitlab", "GitLab CLI" => "glab" | "gitlab cli";
    "ghactions", "GitHub Actions Runner" => "runner.listener" | "runner.worker" | "runner.pluginhost" | "actions-runner" | "github actions runner";
    "gitextensions", "Git Extensions" => "gitextensions" | "gitextensions.portable" | "git extensions";
    "tortoisegit", "TortoiseGit" => "tortoisegitproc" | "tgitcache" | "tortoisegitmerge" | "tortoisegitblame" | "tortoisegit";
    "mercurial", "Mercurial" => "hg" | "hg-ssh" | "thg" | "tortoisehg" | "mercurial";
    "subversion", "Subversion" => "svn" | "svnadmin" | "svnserve" | "svnlook" | "svnversion" | "svnrdump" | "svnsync" | "subversion";
    "gitlfs", "Git LFS" => "git-lfs" | "git lfs";
    "gitwindows", "Git Bash" => "git-bash" | "git-cmd" | "git bash";
    "tower", "Tower" => "gittower" | "git-tower" | "tower";
    "fossil", "Fossil" => "fossil-scm" | "fossil";
    "jenkins", "Jenkins" => "jenkins-agent" | "jenkins-slave" | "jenkins";
    "circleci", "CircleCI" => "circleci-agent" | "circleci-runner" | "circleci";
    "buildkite", "Buildkite Agent" => "buildkite-agent" | "buildkite agent";
    "drone", "Drone CI" => "drone" | "drone-server" | "drone-runner-docker" | "drone-agent" | "drone ci";

    // Terminals, shells and launchers
    "kitty", "kitty" => "kitty-bin" | "net.kovidgoyal.kitty" | "kitty";
    "gnometerminal", "GNOME Terminal" => "gnome-terminal" | "gnome-terminal-server" | "gnome-terminal-" | "org.gnome.terminal" | "gnome terminal";
    "hyper", "Hyper" => "hyper-canary" | "hyper-terminal" | "hyper";
    "warp", "Warp" => "warp-terminal" | "warp-preview" | "warpterminal" | "dev.warp.warp-stable" | "warp";
    "tmux", "tmux" => "tmux: server" | "tmux: client" | "tmux";
    "bash", "Bash" => "bash-5.2" | "bash-5.3" | "bash";
    "zsh", "Zsh" => "zsh-5.9" | "zsh";
    "fish", "fish" => "fish_indent" | "fish_key_reader" | "fish";
    "nushell", "Nushell" => "nu" | "nu_plugin_query" | "nu_plugin_formats" | "nushell";
    "starship", "Starship" => "starship-preset" | "starship";
    "raycast", "Raycast" => "com.raycast.macos" | "raycast";
    "alfred", "Alfred" => "alfred 4" | "alfred 5" | "alfred preferences" | "alfred 5 preferences" | "alfred";
    "chocolatey", "Chocolatey" => "choco" | "chocolateygui" | "chocolatey gui" | "chocolatey";

    // Web testing and browser engines
    "webkit", "WebKit" => "webkitwebprocess" | "webkitnetworkprocess" | "webkitgpuprocess" | "com.apple.webkit.webcontent" | "com.apple.webkit.networking" | "com.apple.webkit.gpu" | "webkit";
    "selenium", "Selenium" => "selenium-server" | "selenium-manager" | "selenium-side-runner" | "selenium";
    "puppeteer", "Puppeteer" => "puppeteer-cli" | "puppeteer";
    "playwright", "Playwright" => "playwright-cli" | "playwright-core" | "playwright";

    // Game engines, editors, platform clients and emulators
    "gamemaker", "GameMaker" => "gamemakerstudio" | "gamemakerstudio2" | "gamemaker studio 2" | "gamemaker-beta" | "gamemakerbeta" | "gamemaker";
    "cocos", "Cocos Creator" => "cocoscreator" | "cocos" | "cocos dashboard" | "cocosdashboard" | "cocos creator";
    "cryengine", "CRYENGINE" => "crysystem" | "cryengine launcher" | "cryenginelauncher" | "cryeditor" | "cryengine";
    "bevy", "Bevy CLI" => "bevy" | "bevy_cli" | "bevy cli";
    "robloxstudio", "Roblox Studio" => "robloxstudio" | "robloxstudiobeta" | "robloxstudiolauncherbeta" | "roblox studio";
    "love", "LÖVE" => "löve" | "love" | "love2d" | "org.love2d.love2d" | "lÖve";
    "renpy", "Ren'Py" => "renpy" | "renpy-launcher" | "renpyw" | "ren'py";
    "monogame", "MonoGame" => "mgcb" | "mgcb-editor" | "mgcb-editor-wpf" | "dotnet-mgcb" | "dotnet-mgcb-editor" | "monogame";
    "construct", "Construct 3" => "construct3" | "construct 3";
    "playcanvas", "PlayCanvas" => "playcanvas-editor" | "playcanvas";
    "lutris", "Lutris" => "net.lutris.lutris" | "lutris";
    "retroarch", "RetroArch" => "retroarch-wayland" | "org.libretro.retroarch" | "retroarch";
    "itch", "itch.io" => "itch" | "itch-setup" | "io.itch.itch" | "itch.io";
    "dolphinemu", "Dolphin Emulator" => "dolphin-emu" | "dolphin-emu-qt2" | "org.dolphinemu.dolphinemu" | "dolphin emulator";
    "heroic", "Heroic Games Launcher" => "heroic" | "heroicgameslauncher" | "com.heroicgameslauncher.hgl" | "heroic games launcher";
    "wine", "Wine" => "wine64" | "wine-preloader" | "wine64-preloader" | "wineserver" | "wineserver64" | "wineboot" | "winecfg" | "wine";
    "ea", "EA app" => "eadesktop" | "ealauncher" | "eabackgroundservice" | "ea desktop" | "ea app";
    "ubisoft", "Ubisoft Connect" => "ubisoftconnect" | "ubisoftgamelauncher" | "upc" | "uplaywebcore" | "ubisoft connect";
    "rockstar", "Rockstar Games Launcher" => "rockstarservice" | "rockstargameslauncher" | "socialclubhelper" | "rockstar games launcher";
    "nexus", "Nexus Mods" => "nexusmods" | "nexus mods app" | "nexus mods";
    "curseforge", "CurseForge" => "curseforge-agent" | "curseforge";
    "modrinth", "Modrinth App" => "modrinth" | "modrinthapp" | "com.modrinth.theseus" | "modrinth app";
    "xbox", "Xbox" => "xboxapp" | "xboxpcapp" | "xboxgamebar" | "gamebar" | "gamebarftserver" | "xbox";
    "amazongames", "Amazon Games" => "amazon games app" | "amazongames" | "amazongamesservices" | "amazon games";

    // Graphics, design, 3D and multimedia
    "sketch", "Sketch" => "sketchtool" | "sketch-beta" | "sketch";
    "sketchup", "SketchUp" => "sketchup pro" | "sketchup viewer" | "sketchup";
    "maya", "Autodesk Maya" => "maya" | "mayabatch" | "mayapy" | "autodesk maya";
    "autocad", "AutoCAD" => "acad" | "acadlt" | "autodesk autocad" | "autocad";
    "autodesk", "Autodesk 3ds Max" => "3dsmax" | "3dsmaxcmd" | "3ds max" | "autodesk 3ds max";
    "autodesk", "Autodesk Fusion" => "fusion360" | "fusion 360" | "autodesk fusion 360" | "autodesk fusion";
    "freecad", "FreeCAD" => "freecadcmd" | "org.freecad.freecad" | "freecad";
    "openscad", "OpenSCAD" => "org.openscad.openscad" | "openscad";
    "kicad", "KiCad" => "eeschema" | "pcbnew" | "gerbview" | "kicad-cli" | "org.kicad.kicad" | "kicad";
    "cinema", "Cinema 4D" => "cinema4d" | "cinema 4d team render client" | "maxon cinema 4d" | "cinema 4d";
    "houdini", "Houdini" => "houdinifx" | "houdinicore" | "houdiniapprentice" | "hython" | "houdini";
    "affinity", "Affinity" => "affinity by canva" | "affinity";
    "designer", "Affinity Designer" => "affinitydesigner" | "affinity designer 2" | "affinity designer";
    "photo", "Affinity Photo" => "affinityphoto" | "affinity photo 2" | "affinity photo";
    "publisher", "Affinity Publisher" => "affinitypublisher" | "affinity publisher 2" | "affinity publisher";
    "canva", "Canva" => "com.canva.canvaeditor" | "canva desktop" | "canva";
    "aseprite", "Aseprite" => "org.aseprite.aseprite" | "aseprite";
    "coreldraw", "CorelDRAW" => "coreldrw" | "corel draw" | "coreldraw";
    "indesign", "Adobe InDesign" => "indesign" | "adobe indesign";
    "audition", "Adobe Audition" => "audition" | "adobe audition";
    "dreamweaver", "Adobe Dreamweaver" => "dreamweaver" | "adobe dreamweaver";
    "adobexd", "Adobe XD" => "adobexd" | "xd" | "adobe xd";
    "shotcut", "Shotcut" => "org.shotcut.shotcut" | "shotcut";
    "kdenlive", "Kdenlive" => "org.kde.kdenlive" | "kdenlive";
    "ableton", "Ableton Live" => "ableton live 11 suite" | "ableton live 12 suite" | "ableton live 11 standard" | "ableton live 12 standard" | "ableton live 12 intro" | "ableton live";
    "ardour", "Ardour" => "ardour6" | "ardour7" | "ardour8" | "ardour9" | "org.ardour.ardour" | "ardour";
    "lmms", "LMMS" => "io.lmms.lmms" | "lmms";
    "musescore", "MuseScore" => "musescore4" | "mscore" | "mscore4" | "musescore studio" | "org.musescore.musescore" | "musescore";
    "foobar", "foobar2000" => "foobar2000_v2" | "foobar2000";
    "kodi", "Kodi" => "kodi.bin" | "kodi-standalone" | "tv.kodi.kodi" | "kodi";
    "ffmpeg", "FFmpeg" => "ffmpeg-normalize" | "ffmpeg";
    "ffmpeg", "ffprobe" => "ffprobe";
    "ffmpeg", "ffplay" => "ffplay";
    "streamlabs", "Streamlabs Desktop" => "streamlabs obs" | "streamlabs" | "streamlabsdesktop" | "streamlabs desktop";
    "deezer", "Deezer" => "deezer desktop" | "deezer";
    "tidal", "TIDAL" => "tidal-hifi" | "tidalplayer" | "com.mastermindzh.tidal-hifi" | "tidal";
    "ytmusic", "YouTube Music" => "youtube-music" | "ytmdesktop" | "ytmusic" | "youtube music desktop app" | "youtube music";
    "gstreamer", "GStreamer" => "gst-launch-1.0" | "gst-plugin-scanner" | "gst-inspect-1.0" | "gstreamer";

    // Command-line tools, network clients and desktop utilities
    "wireshark", "Wireshark" => "wireshark-qt" | "org.wireshark.wireshark" | "wireshark";
    "wireshark", "TShark" => "dumpcap" | "tshark";
    "curl", "curl" => "curl-win64" | "curl-win32" | "curl";
    "htop", "htop" => "io.github.htop_dev.htop" | "htop";
    "rclone", "rclone" => "rclone-browser" | "rclonebrowser" | "rclone";
    "duplicati", "Duplicati" => "duplicati.server" | "duplicati.service" | "duplicati.gui.trayicon" | "duplicati.commandline" | "duplicati";
    "borg", "BorgBackup" => "borg" | "borgmatic" | "borgbackup";
    "localsend", "LocalSend" => "localsend_app" | "localsend-app" | "org.localsend.localsend_app" | "localsend";
    "sharex", "ShareX" => "sharex-portable" | "sharex";
    "putty", "PuTTY" => "puttygen" | "puttytel" | "psftp" | "pscp" | "plink" | "pageant" | "putty";
    "transmission", "Transmission" => "transmission-qt" | "transmission-gtk" | "transmission-daemon" | "transmission-remote" | "com.transmissionbt.transmission" | "transmission";
    "deluge", "Deluge" => "deluged" | "deluge-gtk" | "deluge-web" | "org.deluge_torrent.deluge" | "deluge";
    "mullvad", "Mullvad VPN" => "mullvad" | "mullvad-daemon" | "mullvad-gui" | "mullvadvpn" | "mullvad vpn";
    "zerotier", "ZeroTier" => "zerotier-one" | "zerotier-one_x64" | "zerotier_desktop_ui" | "zerotier-cli" | "zerotier central" | "zerotier";
    "cloudflared", "cloudflared" => "cloudflare tunnel" | "cloudflared";
    "cloudflare", "Cloudflare WARP" => "cloudflare warp" | "warp-svc" | "warp-cli" | "cloudflare_warp";
    "hoppscotch", "Hoppscotch" => "hoppscotch-desktop" | "hoppscotch agent" | "hoppscotch";
    "bruno", "Bruno" => "bru" | "usebruno" | "com.usebruno.bruno" | "bruno";
    "httpie", "HTTPie" => "httpie-desktop" | "httpie desktop" | "httpie";
    "charles", "Charles Proxy" => "charles" | "charlesproxy" | "charles proxy";
    "megasync", "MEGAsync" => "mega desktop app" | "mega-cmd" | "mega-cmd-server" | "megasync";
    "owncloud", "ownCloud" => "owncloud desktop" | "owncloud";
    "icloud", "iCloud" => "icloudservices" | "iclouddrive" | "icloudphotos" | "icloud";

    // Messaging, mail, collaboration and notes
    "mattermost", "Mattermost" => "mattermost-desktop" | "mattermost desktop" | "com.mattermost.desktop" | "mattermost";
    "wechat", "WeChat" => "weixin" | "wechatapp" | "wechatappex" | "com.tencent.xinwechat" | "wechat";
    "line", "LINE" => "lineapp" | "linemgr" | "line launcher" | "line";
    "messenger", "Messenger" => "messenger desktop" | "facebook messenger" | "messengerdesktop" | "messenger";
    "kakaotalk", "KakaoTalk" => "kakaotalkclient" | "kakaotalk";
    "protonmail", "Proton Mail" => "protonmail" | "proton-mail" | "protonmail-desktop" | "proton mail bridge" | "proton-bridge" | "proton mail";
    "protondrive", "Proton Drive" => "protondrive" | "proton-drive" | "protondrive.sync" | "proton drive";
    "tuta", "Tuta Mail" => "tutanota" | "tutanota-desktop" | "tuta-desktop" | "de.tutao.tutanota" | "tuta mail";
    "teamspeak", "TeamSpeak" => "ts3client_win64" | "ts3client_win32" | "ts3client_linux_amd64" | "teamspeak 3 client" | "teamspeak3" | "teamspeak-client" | "teamspeak";
    "mumble", "Mumble" => "mumble11x" | "info.mumble.mumble" | "mumble";
    "wire", "Wire" => "wire-desktop" | "com.wire.wire" | "wire";
    "guilded", "Guilded" => "guilded-desktop" | "guilded";
    "rocketchat", "Rocket.Chat" => "rocketchat" | "rocketchat-desktop" | "rocket.chat+" | "chat.rocket.rocketchat" | "rocket.chat";
    "jitsi", "Jitsi Meet" => "jitsi-meet" | "jitsi" | "jitsi meet desktop" | "org.jitsi.jitsi_meet" | "jitsi meet";
    "zulip", "Zulip" => "zulip-desktop" | "org.zulip.zulip" | "zulip";
    "linear", "Linear" => "linear-desktop" | "linear desktop" | "linear";
    "clickup", "ClickUp" => "clickup desktop" | "clickup";
    "trello", "Trello" => "trello desktop" | "trello";
    "todoist", "Todoist" => "todoist-linux" | "com.todoist.todoist" | "todoist";
    "ticktick", "TickTick" => "ticktick-desktop" | "com.ticktick.task" | "ticktick";
    "logseq", "Logseq" => "com.logseq.logseq" | "logseq";
    "simplenote", "Simplenote" => "com.simplenote.simplenote" | "simplenote";
    "evernote", "Evernote" => "evernote helper" | "evernoteclipper" | "evernote";
    "joplin", "Joplin" => "joplin-desktop" | "joplin-desktop-bin" | "net.cozic.joplin_desktop" | "joplin";
    "authy", "Authy" => "authy desktop" | "authy";
    "anytype", "Anytype" => "anytype-helper" | "anytype-desktop" | "io.anytype.anytype" | "anytype";

    // Database engines and clients
    "sqlite", "SQLite" => "sqlite3" | "sqlite3_analyzer" | "sqlite";
    "duckdb", "DuckDB" => "duckdb_cli" | "duckdb";
    "clickhouse", "ClickHouse" => "clickhouse-server" | "clickhouse-client" | "clickhouse-local" | "clickhouse-keeper" | "clickhouse";
    "cassandra", "Apache Cassandra" => "cassandra" | "cqlsh" | "apache cassandra";
    "scylla", "ScyllaDB" => "scylla" | "scylla-manager" | "scylladb";
    "couchdb", "Apache CouchDB" => "couchdb" | "couchjs" | "apache couchdb";
    "influxdb", "InfluxDB" => "influxd" | "influx" | "influxdb3" | "influxdb";
    "neo4j", "Neo4j" => "neo4j desktop" | "neo4j-admin" | "neo4j-desktop" | "neo4j";
    "rabbitmq", "RabbitMQ" => "rabbitmq-server" | "rabbitmqctl" | "rabbitmq-diagnostics" | "rabbitmq";
    "nats", "NATS" => "nats-server" | "nats-streaming-server" | "nats";
    "kafka", "Apache Kafka" => "kafka" | "kafka-server-start" | "kafka-run-class" | "kafka-topics" | "apache kafka";
    "keydb", "KeyDB" => "keydb-server" | "keydb-cli" | "keydb-sentinel" | "keydb";
    "valkey", "Valkey" => "valkey-server" | "valkey-cli" | "valkey-sentinel" | "valkey";
    "opensearch", "OpenSearch" => "opensearch-dashboards" | "opensearch";
    "solr", "Apache Solr" => "solr" | "solr-foreground" | "apache solr";
    "liquibase", "Liquibase" => "liquibase-cli" | "liquibase";
    "flyway", "Flyway" => "flyway-commandline" | "flyway desktop" | "flyway";
    "supabase", "Supabase" => "supabase-cli" | "supabase";
    "firebase", "Firebase CLI" => "firebase" | "firebase-tools" | "firebase cli";
    "prisma", "Prisma" => "prisma-language-server" | "prisma-studio" | "prisma studio" | "prisma";
    "beekeeper", "Beekeeper Studio" => "beekeeper-studio" | "beekeeperstudio" | "io.beekeeperstudio.studio" | "beekeeper studio";
    "sqldev", "Oracle SQL Developer" => "sqldeveloper" | "sqldeveloper64" | "sqldeveloperw" | "oracle sql developer";
    "databricks", "Databricks CLI" => "databricks" | "databricks cli";
    "snowflake", "SnowSQL" => "snowsqlcli" | "snowsql";
    "dbt", "dbt" => "dbt-core" | "dbt";
    "minio", "MinIO" => "minio-server" | "minio";
    "metabase", "Metabase" => "metabase-cli" | "metabase";

    // Servers, observability and containers
    "airflow", "Apache Airflow" => "airflow" | "airflow-scheduler" | "airflow-webserver" | "apache airflow";
    "flink", "Apache Flink" => "flink" | "flink-console" | "apache flink";
    "hadoop", "Apache Hadoop" => "hadoop" | "hdfs" | "apache hadoop";
    "logstash", "Logstash" => "logstash-plugin" | "logstash";
    "kibana", "Kibana" => "kibana-plugin" | "kibana";
    "beats", "Filebeat" => "filebeat";
    "beats", "Metricbeat" => "metricbeat";
    "beats", "Winlogbeat" => "winlogbeat";
    "splunk", "Splunk" => "splunkd" | "splunkweb" | "splunk";
    "otel", "OpenTelemetry Collector" => "otelcol" | "otelcol-contrib" | "opentelemetry collector";
    "jaeger", "Jaeger" => "jaeger-agent" | "jaeger-collector" | "jaeger-query" | "jaeger-all-in-one" | "jaeger";
    "datadog", "Datadog Agent" => "datadog-agent" | "datadogagent" | "ddagent" | "datadog agent";
    "newrelic", "New Relic" => "newrelic" | "newrelic-infra" | "newrelic-daemon" | "new relic";
    "sentry", "Sentry CLI" => "sentry-cli" | "sentry cli";
    "graylog", "Graylog" => "graylog-server" | "graylog-sidecar" | "graylog";
    "caddy", "Caddy" => "caddy2" | "caddy";
    "envoy", "Envoy" => "envoy-static" | "envoy";
    "haproxy", "HAProxy" => "haproxy-systemd-wrapper" | "haproxy";
    "tomcat", "Apache Tomcat" => "tomcat" | "tomcat8" | "tomcat9" | "tomcat10" | "tomcat11" | "apache tomcat";
    "lighttpd", "lighttpd" => "lighttpd-angel" | "lighttpd";
    "consul", "Consul" => "consul-k8s" | "consul";
    "nomad", "Nomad" => "nomad-driver-podman" | "nomad";
    "vault", "HashiCorp Vault" => "vault" | "vault-agent" | "hashicorp vault";
    "terraform", "Terraform" => "terraform-ls" | "terraform";
    "vagrant", "Vagrant" => "vagrant-vmware-utility" | "vagrant";
    "pulumi", "Pulumi" => "pulumi-language-nodejs" | "pulumi-language-python" | "pulumi";
    "ansible", "Ansible" => "ansible-playbook" | "ansible-galaxy" | "ansible-vault" | "ansible-config" | "ansible-pull" | "ansible";
    "chef", "Chef" => "chef-client" | "chef-solo" | "chef-workstation" | "chef";
    "puppet", "Puppet" => "puppetserver" | "puppet-agent" | "puppet";
    "packer", "Packer" => "packer-plugin" | "packer";
    "tofu", "OpenTofu" => "tofu" | "opentofu";
    "rancher", "Rancher Desktop" => "rancher-desktop" | "rancher desktop backend" | "rdctl" | "rancher desktop";
    "containerd", "containerd" => "containerd-shim" | "containerd-shim-runc-v2" | "containerd-shim-runc-v1" | "ctr" | "containerd";
    "helm", "Helm" => "helm";
    "k3s", "K3s" => "k3s-server" | "k3s-agent" | "k3s";
    "lens", "Lens" => "lens desktop" | "openlens" | "lens-desktop" | "lens";
    "argocd", "Argo CD" => "argocd" | "argocd-server" | "argocd-repo-server" | "argocd-application-controller" | "argo cd";
    "etcd", "etcd" => "etcdctl" | "etcdutl" | "etcd";
    "openstack", "OpenStack CLI" => "openstack" | "openstack cli";
    "aws", "AWS CLI" => "aws" | "aws_completer" | "aws cli";
    "googlecloud", "Google Cloud CLI" => "gcloud" | "gsutil" | "google cloud cli";
    "azure", "Azure CLI" => "az" | "azd" | "azure cli";
    "heroku", "Heroku" => "heroku-cli" | "heroku";
    "vercel", "Vercel" => "vercel-cli" | "vercel";
    "netlify", "Netlify" => "netlify-cli" | "netlify";
    "fly", "Fly.io CLI" => "flyctl" | "fly.io cli";
    "ngrok", "ngrok" => "ngrokd" | "ngrok";
    "qemu", "QEMU" => "qemu-system-x86_64" | "qemu-system-aarch64" | "qemu-system-i386" | "qemu-system-arm" | "qemu-system-riscv64" | "qemu-system-ppc64" | "qemu-kvm" | "qemu-img" | "qemu-nbd" | "qemu";
    "multipass", "Multipass" => "multipassd" | "multipass.gui" | "multipass gui" | "multipass";
    "hyperv", "Hyper-V" => "vmms" | "vmwp" | "vmcompute" | "vmconnect" | "hyper-v";

    // Compilers, SDKs and build tools
    "android", "Android Debug Bridge" => "adb" | "adb-server" | "android debug bridge";
    "android", "Android Emulator" => "emulator64-x86" | "emulator64-arm" | "android emulator";
    "cmake", "CMake" => "cmake-gui" | "ctest" | "cpack" | "ccmake" | "cmake";
    "bazel", "Bazel" => "bazelisk" | "bazel-real" | "bazel";
    "gcc", "GCC" => "g++" | "cc1" | "cc1plus" | "gcc-ar" | "gcc-nm" | "gcc-ranlib" | "mingw32-gcc" | "mingw32-g++" | "x86_64-w64-mingw32-gcc" | "x86_64-linux-gnu-gcc" | "gcc";
    "clang", "Clang" => "clang++" | "clang-cl" | "clangd" | "clang-tidy" | "clang-format" | "lld" | "lld-link" | "llvm-ar" | "llvm-config" | "clang";
    "msbuild", "MSBuild" => "msbuildtaskhost" | "msbuildtaskhostnodemode" | "msbuild";
    "gradle", "Gradle" => "gradlew" | "gradle-daemon" | "gradle";
    "maven", "Apache Maven" => "mvn" | "mvnd" | "mvnw" | "maven" | "apache maven";
    "ant", "Apache Ant" => "ant" | "ant-launcher" | "apache ant";
    "kotlin", "Kotlin" => "kotlinc" | "kotlinc-jvm" | "kotlin-language-server" | "kotlin";
    "scala", "Scala" => "scalac" | "scala-cli" | "scala";
    "clojure", "Clojure" => "clojure-lsp" | "clojure";
    "julia", "Julia" => "juliaup" | "julia-lts" | "julia";
    "lua", "Lua" => "luac" | "luajit" | "lua5.1" | "lua5.2" | "lua5.3" | "lua5.4" | "lua5.5" | "lua-language-server" | "lua";
    "perl", "Perl" => "perl5" | "wperl" | "perl";
    "swift", "Swift" => "swiftc" | "swift-driver" | "sourcekit-lsp" | "swift-frontend" | "swift-build" | "swift-package" | "swift";
    "elixir", "Elixir" => "elixirc" | "iex" | "elixir-ls" | "elixir";
    "erlang", "Erlang" => "erl" | "erlc" | "beam" | "beam.smp" | "werl" | "erlang";
    "haskell", "Haskell" => "ghc" | "ghci" | "ghc-pkg" | "runghc" | "haskell-language-server" | "cabal" | "haskell";
    "ocaml", "OCaml" => "ocamlc" | "ocamlopt" | "ocamllsp" | "opam" | "ocaml";
    "crystal", "Crystal" => "crystal-compiler" | "crystal";
    "zig", "Zig" => "zls" | "zig";
    "nim", "Nim" => "nimble" | "nimsuggest" | "nim";
    "groovy", "Groovy" => "groovyc" | "groovysh" | "groovy";
    "racket", "Racket" => "drracket" | "gracket" | "raco" | "racket";
    "rstats", "R" => "rgui" | "rterm" | "rscript" | "r";
    "dart", "Dart" => "dartaotruntime" | "dartvm" | "dartdev" | "dart-lsp" | "dart";
    "flutter", "Flutter" => "flutter-tester" | "flutter_tester" | "flutter_tools" | "flutter";
    "nuget", "NuGet" => "nugetcommandline" | "nuget";
    "mono", "Mono" => "mono-sgen" | "mono-boehm" | "mcs" | "mono";
    "nvm", "nvm" => "nvm-windows" | "nvm";
    "typescript", "TypeScript" => "tsc" | "tsserver" | "typescript-language-server" | "typescript";
    "vite", "Vite" => "vite-node" | "vite";
    "vitest", "Vitest" => "vitest-worker" | "vitest";
    "webpack", "webpack" => "webpack-cli" | "webpack-dev-server" | "webpack";
    "rollup", "Rollup" => "rollup-cli" | "rollup";
    "esbuild", "esbuild" => "esbuild-windows-64" | "esbuild";
    "prettier", "Prettier" => "prettierd" | "prettier";
    "eslint", "ESLint" => "eslint_d" | "vscode-eslint-language-server" | "eslint";
    "biome", "Biome" => "biome-cli" | "biome";
    "jest", "Jest" => "jest-worker" | "jest";
    "tailwind", "Tailwind CSS" => "tailwindcss" | "tailwindcss-language-server" | "tailwind css";
    "turbo", "Turborepo" => "turbo" | "turbo-daemon" | "turborepo";
    "nextjs", "Next.js" => "next-server" | "next-router-worker" | "next-render-worker" | "next.js";
    "astro", "Astro" => "astro-ls" | "astro";
    "composer", "Composer" => "composer.phar" | "composer";
    "poetry", "Poetry" => "poetry-core" | "poetry";
    "pypi", "pip" => "pip3" | "pip-compile" | "pip";
    "pipx", "pipx" => "pipx";
    "uv", "uv" => "uvx" | "uv";
    "ruff", "Ruff" => "ruff-lsp" | "ruff";
    "pytest", "pytest" => "py.test" | "pytest3" | "pytest";
    "pytorch", "PyTorch" => "torchrun" | "torchserve" | "torch_shm_manager" | "pytorch";
    "tensorflow", "TensorFlow" => "tensorboard" | "tensorflow_model_server" | "tensorflow";

    // Open-source desktop tools, self-hosted services and media servers
    "btop", "btop" => "btop++" | "btop";
    "fd", "fd" => "fd" | "fdfind";
    "fastfetch", "Fastfetch" => "fastfetch";
    "bat", "bat" => "bat" | "batcat";
    "gitui", "GitUI" => "gitui";
    "k9s", "K9s" => "k9s";
    "minikube", "Minikube" => "minikube" | "minikube-linux-amd64" | "minikube-darwin-arm64";
    "powertoys", "PowerToys" => "powertoys" | "microsoft powertoys";
    "powertoys", "PowerToys Run" => "powertoys.powerlauncher" | "powertoys run";
    "powertoys", "PowerToys Settings" => "powertoys.settings" | "powertoys settings";
    "powertoys", "FancyZones" => "powertoys.fancyzones" | "fancyzones" | "fancyzoneseditor";
    "powertoys", "PowerToys Awake" => "powertoys.awake" | "powertoys awake";
    "powertoys", "PowerToys Color Picker" => "powertoys.colorpickerui" | "powertoys.colorpicker" | "powertoys color picker";
    "powertoys", "PowerToys Keyboard Manager" => "powertoys.keyboardmanagerengine" | "powertoys.keyboardmanagereditor" | "powertoys keyboard manager";
    "powertoys", "PowerToys Mouse Utilities" => "powertoys.mouseutils" | "powertoys mouse utilities";
    "powertoys", "PowerToys PowerRename" => "powertoys.powerrename" | "powertoys powerrename";
    "yazi", "Yazi" => "yazi-fm" | "yazi";
    "zellij", "Zellij" => "zellij-server" | "zellij";
    "glances", "Glances" => "glances-web" | "glances";
    "goaccess", "GoAccess" => "goaccess";
    "netdata", "Netdata" => "netdata-agent" | "netdata";
    "traefik", "Traefik" => "traefik-proxy" | "traefik";
    "netbird", "NetBird" => "netbird-ui" | "netbird-client" | "netbird";
    "keepass", "KeePass" => "keepass2" | "keepass password safe" | "org.keepass.keepass" | "keepass";
    "loki", "Grafana Loki" => "loki" | "loki-linux-amd64" | "grafana loki";
    "restic", "restic" => "restic";
    "handbrake", "HandBrake" => "handbrakecli" | "ghb" | "fr.handbrake.ghb" | "handbrake";
    "windirstat", "WinDirStat" => "windirstat64" | "windirstat32" | "windirstat";
    "fleet", "JetBrains Fleet" => "fleet" | "fleet64" | "fleet.sh" | "fleet-backend" | "jetbrains fleet";
    "sublimemerge", "Sublime Merge" => "sublime_merge" | "smerge" | "sublime merge";
    "sqlitebrowser", "DB Browser for SQLite" => "sqlitebrowser" | "org.sqlitebrowser.sqlitebrowser" | "db browser for sqlite";
    "xpipe", "XPipe" => "xpipe-daemon" | "xpipe";
    "deepl", "DeepL" => "deepl translate" | "deepl translator" | "deeplwindows" | "deepl";
    "codeserver", "code-server" => "code-server-oss" | "code-server";
    "openwebui", "Open WebUI" => "open-webui" | "openwebui" | "open webui";
    "kiwix", "Kiwix" => "kiwix-desktop" | "kiwix-serve" | "org.kiwix.desktop" | "kiwix";
    "frp", "frpc" => "frpc";
    "frp", "frps" => "frps";
    "alertmanager", "Alertmanager" => "prometheus-alertmanager" | "alertmanager";
    "stremio", "Stremio" => "stremio-runtime" | "stremio-service" | "com.stremio.stremio" | "stremio";
    "homebrew", "Homebrew" => "brew" | "homebrew";
    "filebrowser", "File Browser" => "filebrowser" | "filebrowser-cli" | "file browser";
    "jellyseerr", "Jellyseerr" => "jellyseerr";
    "sonarr", "Sonarr" => "sonarr.console" | "nzbdrone" | "sonarr";
    "radarr", "Radarr" => "radarr.console" | "radarr";
    "prowlarr", "Prowlarr" => "prowlarr.console" | "prowlarr";
    "readarr", "Readarr" => "readarr.console" | "readarr";
    "lidarr", "Lidarr" => "lidarr.console" | "lidarr";
    "bazarr", "Bazarr" => "bazarr.py" | "bazarr";
    "sabnzbd", "SABnzbd" => "sabnzbdplus" | "sabnzbd.py" | "sabnzbd";
    "portainer", "Portainer" => "portainer-agent" | "portainer";
    "vaultwarden", "Vaultwarden" => "vaultwarden-server" | "vaultwarden";
    "mosquitto", "Eclipse Mosquitto" => "mosquitto" | "mosquitto_pub" | "mosquitto_sub" | "eclipse mosquitto";
    "tvheadend", "Tvheadend" => "tvheadend";
    "nodered", "Node-RED" => "nodered" | "node-red-pi" | "node-red";
    "homeassistant", "Home Assistant" => "hass" | "homeassistant" | "home-assistant" | "home assistant";
    "rdp", "Microsoft Remote Desktop" => "mstsc" | "msrdc" | "remote desktop connection" | "com.microsoft.rdc.macos" | "microsoft remote desktop";
}

/// Browser processes may lack an individual top-level window.
pub fn is_browser_icon(icon: &str) -> bool {
    matches!(
        icon,
        "chrome"
            | "edge"
            | "firefox"
            | "brave"
            | "opera"
            | "operagx"
            | "vivaldi"
            | "safari"
            | "arc"
            | "tor"
            | "zen"
            | "librewolf"
            | "chromium"
            | "yandex"
            | "midori"
            | "palemoon"
            | "seamonkey"
            | "falkon"
            | "qutebrowser"
            | "maxthon"
            | "duckduckgo"
            | "floorp"
            | "helium"
            | "mullvadbrowser"
            | "ucbrowser"
            | "ffdev"
            | "ffnightly"
            | "chromecanary"
            | "chromebeta"
            | "chromedev"
            | "edgedev"
            | "bravenightly"
            | "vivaldisnapshot"
            | "operadev"
    )
}

fn basename(input: &str) -> &str {
    let path = input.trim().trim_matches('"');
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

// Match installation directories only for ambiguous launchers. For example,
// "browser.exe" alone may belong to any number of unrelated applications.
fn distribution(path: &str, name: &str) -> Option<Identity> {
    if !matches!(
        name,
        "browser" | "firefox" | "chrome" | "opera" | "msedge" | "brave" | "vivaldi"
    ) {
        return None;
    }
    for component in path.trim_matches('"').rsplit(['/', '\\']).skip(1).take(4) {
        let variant = match (name, component.to_ascii_lowercase().as_str()) {
            ("browser", "yandex" | "yandexbrowser" | "yandex browser") => {
                return Some((crate::i18n::text::yandex_browser(), "yandex"));
            }
            ("firefox", "firefox developer edition") => "firefox-developer-edition",
            ("firefox", "firefox nightly" | "nightly") => "firefox-nightly",
            ("firefox", "tor browser" | "tor-browser") => "tor-browser",
            ("firefox", "mullvad browser" | "mullvad-browser") => "mullvad-browser",
            ("chrome", "chrome sxs" | "google chrome canary") => "chrome-canary",
            ("chrome", "chrome beta" | "google chrome beta") => "chrome-beta",
            ("chrome", "chrome dev" | "google chrome dev") => "chrome-dev",
            ("chrome", "chromium" | "chromium-browser") => "chromium",
            ("msedge", "edge dev") => "microsoft-edge-dev",
            ("opera", "opera gx") => "opera gx",
            ("opera", "opera developer") => "opera-developer",
            ("brave", "brave-browser-nightly") => "brave-browser-nightly",
            ("vivaldi", "vivaldi snapshot") => "vivaldi-snapshot",
            _ => continue,
        };
        return lookup(variant);
    }
    None
}

fn versioned(name: &str) -> Option<Identity> {
    for (prefix, canonical) in [
        ("python3.", "python"),
        ("pip3.", "pip"),
        ("clang-", "clang"),
        ("clang++-", "clang"),
        ("clangd-", "clang"),
        ("gcc-", "gcc"),
        ("g++-", "gcc"),
        ("electron", "electron"),
        ("php-fpm", "php"),
    ] {
        if let Some(version) = name.strip_prefix(prefix)
            && !version.is_empty()
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        {
            return lookup(canonical);
        }
    }
    // Official Windows ZIPs use names such as Godot_v4.4.1-stable_win64.exe.
    if let Some(build) = name.strip_prefix("godot_v")
        && let Some((version, target)) = build.split_once("-stable")
        && matches!(
            target,
            "_win64"
                | "_win32"
                | "_win64_console"
                | "_mono_win64"
                | "_mono_win64_console"
                | "_linux.x86_64"
                | "_linux.arm64"
                | "_mono_linux.x86_64"
        )
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    {
        return lookup("godot");
    }
    None
}

pub fn app_identity(binary: &str) -> Option<Identity> {
    let lower = basename(binary).to_ascii_lowercase();
    // A reverse-DNS bundle ID can itself end in ".desktop".
    if lower.ends_with(".desktop")
        && let Some(app) = lookup(&lower)
    {
        return Some(app);
    }
    let name = [".exe", ".app", ".desktop", ".appimage"]
        .iter()
        .find_map(|suffix| lower.strip_suffix(suffix))
        .unwrap_or(&lower);
    if super::docker_name(name) {
        return Some(("Docker Desktop", "docker"));
    }
    distribution(binary, name)
        .or_else(|| lookup(name))
        .or_else(|| versioned(name))
}

/// A helper borrows its application's icon while keeping its own name and PID.
pub fn app_logo(binary: &str) -> Option<&'static str> {
    if let Some((_, icon)) = app_identity(binary) {
        return Some(icon);
    }
    let lower = basename(binary).to_ascii_lowercase();
    let name = lower.strip_suffix(".exe").unwrap_or(&lower);
    if let Some((parent, kind)) = name.rsplit_once(" helper")
        && matches!(
            kind,
            "" | " (gpu)" | " (renderer)" | " (plugin)" | " (utility)"
        )
        && let Some((_, icon)) = lookup(parent)
    {
        return Some(icon);
    }
    // macOS may report an internal service name for a bundled application.
    let (bundle, _) = binary.split_once(".app/Contents/")?;
    app_identity(bundle).map(|(_, icon)| icon)
}

/// Read the launcher without executing it or expanding shell expressions.
pub fn startup_logo(label: &str, command: &str) -> Option<&'static str> {
    if let Some(icon) = app_logo(label) {
        return Some(icon);
    }
    let start = command.trim_start();
    let executable = if let Some(rest) = start.strip_prefix('"') {
        rest.split_once('"')
            .map(|(path, _)| path)
            .unwrap_or_default()
    } else {
        start.split_whitespace().next().unwrap_or_default()
    };
    if basename(executable) == "flatpak" {
        let mut args = start.split_whitespace().skip(1);
        if args.next() == Some("run")
            && let Some(id) = args.find(|part| !part.starts_with('-'))
            && let Some(icon) = app_logo(id)
        {
            return Some(icon);
        }
    }
    app_logo(executable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn catalog_aliases_resolve_and_assets_are_present() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/apps");
        for &(icon, label, aliases) in CATALOG {
            let path = root.join(format!("{icon}.png"));
            let bytes =
                std::fs::read(&path).unwrap_or_else(|_| panic!("missing {}", path.display()));
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{icon}");
            for alias in aliases {
                assert_eq!(app_identity(alias), Some((label, icon)), "{alias}");
            }
            assert_eq!(app_logo(label), Some(icon), "{label}");
        }
    }

    #[test]
    fn recognize_channels_without_guessing_from_generic_executable_names() {
        for (path, expected) in [
            (
                r"C:\Users\user\AppData\Local\Yandex\YandexBrowser\Application\browser.exe",
                "yandex",
            ),
            (
                r"C:\Program Files\Google\Chrome SxS\Application\chrome.exe",
                "chromecanary",
            ),
            (r"C:\Program Files\Opera GX\134.0\opera.exe", "operagx"),
            (r"C:\Apps\Firefox Developer Edition\firefox.exe", "ffdev"),
            (
                "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Renderer)",
                "code",
            ),
            ("/opt/mullvad-browser/Browser/firefox", "mullvadbrowser"),
            ("Google Chrome Beta Helper (GPU)", "chromebeta"),
            ("Windsurf Helper (Renderer)", "windsurf"),
            ("org.kde.kate.desktop", "kate"),
            ("Godot_v4.4.1-stable_win64.exe", "godot"),
            ("Godot_v4.5-stable_linux.x86_64", "godot"),
            ("UnrealEditor-Cmd.exe", "unreal"),
            ("UnityShaderCompiler.exe", "unity"),
            ("clangd-20", "clang"),
            ("pip3.12", "pypi"),
            ("OpenCode.AppImage", "opencode"),
            ("GH.EXE", "github"),
            ("btop++", "btop"),
            ("PowerToys.FancyZones.exe", "powertoys"),
            ("fdfind", "fd"),
            ("batcat", "bat"),
            ("cargo.exe", "cargo"),
            ("yazi", "yazi"),
        ] {
            assert_eq!(app_logo(path), Some(expected), "{path}");
        }
        for name in [
            "browser.exe",
            r"C:\NotYandex\browser.exe",
            "some_unity.exe",
            "Godot_v4.5-stable_win64_patched.exe",
            "gcc-13.backup",
            "electron-dev-test",
        ] {
            assert_eq!(app_logo(name), None, "{name}");
        }
        assert_eq!(
            startup_logo(
                "Notes",
                "/usr/bin/flatpak run --branch=stable org.kde.kate %F"
            ),
            Some("kate")
        );
    }

    #[test]
    fn helpers_paths_and_labeled_launchers_use_specific_icons() {
        assert_eq!(
            app_logo(r"C:\Program Files\JetBrains\RustRover\bin\rustrover64.EXE"),
            Some("rustrover")
        );
        assert_eq!(app_logo("Microsoft Excel.app"), Some("excel"));
        assert_eq!(app_logo("/usr/bin/python3.13"), Some("python"));
        assert_eq!(app_logo("Google Chrome Helper (GPU)"), Some("chrome"));
        assert!(app_identity("Google Chrome Helper (GPU)").is_none());
        assert_eq!(app_logo("org.telegram.desktop.desktop"), Some("telegram"));
        assert_eq!(
            startup_logo("Work profile", r#""C:\My Tools\Obsidian.exe" --silent"#),
            Some("obsidian")
        );
        assert_eq!(
            startup_logo("Editor", "/usr/bin/code --new-window %F"),
            Some("code")
        );
        for name in [
            "chrome-notes",
            "myword.exe",
            "unknown Helper (GPU)",
            "python3.fake",
            "malware-not-steam.exe",
        ] {
            assert_eq!(app_logo(name), None, "{name}");
        }
    }
}
