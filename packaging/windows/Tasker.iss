[Setup]
AppId=io.github.dvislobokov.Tasker
AppName=Tasker
AppVersion={#TaskerVersion}
AppPublisher=dvislobokov
AppPublisherURL=https://github.com/dvislobokov/tasker
AppSupportURL=https://github.com/dvislobokov/tasker/issues
VersionInfoVersion={#TaskerVersion}.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DefaultDirName={autopf}\Tasker
DisableProgramGroupPage=yes
OutputBaseFilename=Tasker-Windows-x86_64-Setup
SetupIconFile={#TaskerIcon}
UninstallDisplayIcon={app}\Tasker.exe
WizardStyle=modern
LanguageDetectionMethod=uilanguage
Compression=lzma2
SolidCompression=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#TaskerExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#TaskerNotices}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Tasker"; Filename: "{app}\Tasker.exe"
Name: "{autodesktop}\Tasker"; Filename: "{app}\Tasker.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Tasker.exe"; Description: "{cm:LaunchProgram,Tasker}"; Flags: nowait postinstall skipifsilent

#ifdef TaskerShortcut
[UninstallRun]
Filename: "{app}\Tasker.exe"; Parameters: "--remove-tasker-shortcut"; RunOnceId: "TaskerShortcut"; Flags: runhidden waituntilterminated skipifdoesntexist
#endif
