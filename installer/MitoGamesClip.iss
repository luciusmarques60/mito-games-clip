#define AppName "Mito Games Clip"
#define AppVersion "5.0.0"
[Setup]
AppId={{B87A5147-01C0-4FDE-AC9A-2DCD481ED512}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName=Mito Games Clip 5.0 - Universal Edition
AppPublisher=Mito Games Clip
DefaultDirName={localappdata}\Programs\Mito Games Clip
DefaultGroupName=Mito Games Clip
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
MinVersion=10.0
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
OutputDir=..\release
OutputBaseFilename=MitoGamesClip_Setup_Online
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
WizardImageFile=assets\wizard.bmp
WizardSmallImageFile=assets\small.bmp
SetupIconFile=assets\mito.ico
UninstallDisplayIcon={app}\mito.ico
CloseApplications=yes
RestartApplications=no
SetupLogging=yes
VersionInfoVersion=5.0.0.0
VersionInfoDescription=Mito Games Clip Zune Edition - Instalador

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na área de trabalho"; GroupDescription: "Atalhos adicionais:"; Flags: unchecked

[Files]
Source: "..\package-online\MitoGamesClip.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\package-online\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\package-online\Atualizar-Motor.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\package-online\Componentes.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\package-online\mito.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Mito Games Clip"; Filename: "{app}\MitoGamesClip.exe"; WorkingDir: "{app}"; IconFilename: "{app}\mito.ico"
Name: "{group}\Atualizar motor de downloads"; Filename: "{app}\Atualizar-Motor.bat"; WorkingDir: "{app}"
Name: "{group}\Desinstalar Mito Games Clip"; Filename: "{uninstallexe}"
Name: "{userdesktop}\Mito Games Clip"; Filename: "{app}\MitoGamesClip.exe"; WorkingDir: "{app}"; IconFilename: "{app}\mito.ico"; Tasks: desktopicon

[Run]
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\Componentes.ps1"""; Description: "Baixar e instalar componentes multimídia (internet necessária)"; Flags: postinstall skipifsilent waituntilterminated
Filename: "{app}\MitoGamesClip.exe"; Description: "Abrir Mito Games Clip"; Flags: nowait postinstall skipifsilent
