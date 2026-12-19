[Setup]
AppId=AppelStudio.Local
AppName=NoteAI
AppVersion=1.2.1
DefaultDirName={localappdata}\Programs\NoteAI
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=NoteAI-1.2.1-Setup
UninstallDisplayIcon={app}\AppelStudio.exe
Compression=lzma2
WizardStyle=modern
AppMutex=Local\AppelStudio.Rust.v1
[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
[Tasks]
Name: "startup"; Description: "Ouvrir NoteAI au demarrage de Windows"; Flags: unchecked
[Files]
Source: "..\target\release\AppelStudio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "install-stt.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "stt_worker.py"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\docs\STT.md"; DestDir: "{app}\docs"; Flags: ignoreversion
[InstallDelete]
; Shortcuts of the old name, Appel Studio, before the update.
Type: files; Name: "{autoprograms}\Appel Studio.lnk"
Type: files; Name: "{userstartup}\Appel Studio.lnk"
[Icons]
Name: "{autoprograms}\NoteAI"; Filename: "{app}\AppelStudio.exe"
Name: "{userstartup}\NoteAI"; Filename: "{app}\AppelStudio.exe"; Tasks: startup
