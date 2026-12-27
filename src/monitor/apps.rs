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
    "chrome", "Google Chrome" => "chrome" | "google chrome" | "google chrome canary" | "google-chrome" | "google-chrome-stable" | "google-chrome-beta" | "google-chrome-unstable";
    "edge", "Microsoft Edge" => "msedge" | "microsoft edge" | "microsoft-edge" | "microsoft-edge-stable" | "microsoft-edge-dev" | "microsoft-edge-beta";
    "edge", "Microsoft Edge WebView2" => "msedgewebview2" | "microsoft edge webview2";
    "firefox", "Firefox" => "firefox" | "firefox-bin" | "firefox-esr" | "firefox developer edition" | "firefox nightly";
    "brave", "Brave" => "brave" | "brave-browser" | "brave-browser-stable" | "brave browser";
    "opera", "Opera" => "opera" | "opera-stable" | "opera_beta";
    "operagx", "Opera GX" => "opera gx" | "opera-gx" | "opera_gx";
    "vivaldi", "Vivaldi" => "vivaldi" | "vivaldi-bin" | "vivaldi-stable";
    "safari", "Safari" => "safari" | "safari technology preview";
    "arc", "Arc" => "arc" | "the browser company.arc" | "arc browser";
    "tor", "Tor Browser" => "tor browser" | "tor-browser" | "tor-browser-launcher" | "torbrowser";
    "zen", "Zen Browser" => "zen" | "zen-browser" | "zen browser" | "zen-bin";
    "librewolf", "LibreWolf" => "librewolf" | "librewolf-bin";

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
    "code", "Visual Studio Code" => "code" | "visual studio code" | "code - insiders" | "code-insiders" | "code - oss" | "code-oss" | "code-insiders-bin";
    "codium", "VSCodium" => "codium" | "vscodium" | "codium-insiders";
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
    "zed", "Zed" => "zed" | "zed-editor" | "zed-preview" | "zed editor";
    "codex", "Codex" => "codex" | "codex-cli" | "codex-x86_64-pc-windows-msvc" | "codex-aarch64-apple-darwin" | "codex-x86_64-unknown-linux-musl";
    "openai", "ChatGPT" => "chatgpt" | "chatgpt desktop" | "com.openai.chat";
    "claude", "Claude" => "claude" | "claude desktop" | "claude-code";
    "ollama", "Ollama" => "ollama" | "ollama app" | "ollama_llama_server";
    "lmstudio", "LM Studio" => "lm studio" | "lm-studio" | "lmstudio";
    "git", "Git" => "git" | "git-gui";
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
    "rust", "cargo" => "cargo";
    "rust", "rustup" => "rustup";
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
    "unity", "Unity" => "unity" | "unity hub" | "unityhub";
    "unreal", "Unreal Engine" => "unrealeditor" | "ue4editor" | "unrealfrontend" | "unreal engine";
    "godot", "Godot" => "godot" | "godot4" | "godot engine";

    // Utilities and networking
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
}

fn basename(input: &str) -> &str {
    let path = input.trim().trim_matches('"');
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub fn app_identity(binary: &str) -> Option<Identity> {
    let lower = basename(binary).to_ascii_lowercase();
    // A reverse-DNS bundle ID can itself end in ".desktop".
    if lower.ends_with(".desktop")
        && let Some(app) = lookup(&lower)
    {
        return Some(app);
    }
    let name = [".exe", ".app", ".desktop"]
        .iter()
        .find_map(|suffix| lower.strip_suffix(suffix))
        .unwrap_or(&lower);
    if super::docker_name(name) {
        return Some(("Docker Desktop", "docker"));
    }
    if let Some(version) = name.strip_prefix("python3.")
        && !version.is_empty()
        && version.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(("Python", "python"));
    }
    lookup(name)
}

/// A helper borrows its application's icon while keeping its own name and PID.
pub fn app_logo(binary: &str) -> Option<&'static str> {
    if let Some((_, icon)) = app_identity(binary) {
        return Some(icon);
    }
    let lower = basename(binary).to_ascii_lowercase();
    let (parent, kind) = lower.rsplit_once(" helper")?;
    match kind {
        "" | " (gpu)" | " (renderer)" | " (plugin)" | " (utility)" => {
            lookup(parent).map(|(_, icon)| icon)
        }
        _ => None,
    }
}

/// Recognize quoted Run paths and simple XDG Exec entries without executing them.
pub fn startup_logo(label: &str, command: &str) -> Option<&'static str> {
    app_logo(label).or_else(|| {
        let start = command.trim_start();
        let executable = if let Some(rest) = start.strip_prefix('"') {
            rest.split_once('"')?.0
        } else {
            start.split_whitespace().next()?
        };
        app_logo(executable)
    })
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
