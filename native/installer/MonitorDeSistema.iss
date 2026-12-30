#ifndef AppVersion
  #define AppVersion "0.2.0"
#endif

#define AppExeName "monitor-de-sistema.exe"

[Setup]
AppId={{7c3dce30-13ca-4bb3-96e7-03c559382893}
AppName=Monitor de sistema
AppVersion={#AppVersion}
AppVerName=Monitor de sistema {#AppVersion}
DefaultDirName={localappdata}\Programs\Monitor de sistema
DefaultGroupName=Monitor de sistema
DisableProgramGroupPage=yes
UninstallDisplayName=Monitor de sistema
UninstallDisplayIcon={app}\{#AppExeName}
SetupIconFile=..\assets\logo.ico
OutputDir=..\dist
OutputBaseFilename=Monitor-de-sistema-Setup-{#AppVersion}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
Uninstallable=yes

[Languages]
Name: "pt_BR"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar um atalho na área de trabalho"; GroupDescription: "Atalhos adicionais:"; Flags: unchecked

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Monitor de sistema"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\Monitor de sistema"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Iniciar o Monitor de sistema"; Flags: nowait postinstall skipifsilent
