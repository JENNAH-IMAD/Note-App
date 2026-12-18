[Setup]
AppId=AppelStudio.Local
AppName=Appel Studio
AppVersion=1.2.1
DefaultDirName={localappdata}\Programs\Appel Studio
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Appel-Studio-1.2.1-Setup
UninstallDisplayIcon={app}\AppelStudio.exe
Compression=lzma2
WizardStyle=modern
AppMutex=Local\AppelStudio.Rust.v1
[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
[Tasks]
Name: "startup"; Description: "Ouvrir Appel Studio au demarrage de Windows"; Flags: unchecked
[Files]
Source: "..\target\release\AppelStudio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "install-stt.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "stt_worker.py"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\docs\STT.md"; DestDir: "{app}\docs"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\Appel Studio"; Filename: "{app}\AppelStudio.exe"
Name: "{userstartup}\Appel Studio"; Filename: "{app}\AppelStudio.exe"; Tasks: startup
