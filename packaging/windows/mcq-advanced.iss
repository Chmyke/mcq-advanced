; Windows installer of MCQ Advanced: one program, the Studio, to write a paper, give it to a class
; and read its results. Students need nothing installed: a browser is enough.
; Built by tools/package-windows.ps1, which passes the version: ISCC /DAppVersion=x.y.z
; Per-user install, no administrator rights. Keep this file pure ASCII.
#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=x.y.z
#endif
[Setup]
AppId={{5B0F3C8E-2D4A-4E61-9B7A-6C1E8F2A9D43}
AppName=MCQ Advanced
AppVersion={#AppVersion}
AppPublisher=Mickael Mancini
AppPublisherURL=https://mickaelmancini.com/mcq-advanced/
AppSupportURL=https://github.com/Chmyke/mcq-advanced
DefaultDirName={localappdata}\Programs\MCQ Advanced
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
SetupIconFile=..\icons\mcq-studio.ico
UninstallDisplayIcon={app}\mcq-studio.exe
Compression=lzma2
SolidCompression=yes
OutputDir=..\..\target\dist
OutputBaseFilename=MCQ-Advanced-Setup-{#AppVersion}
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
[Files]
Source: "..\..\target\release\mcq-studio.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
[Icons]
Name: "{autoprograms}\MCQ Advanced Studio"; Filename: "{app}\mcq-studio.exe"
Name: "{autodesktop}\MCQ Advanced Studio"; Filename: "{app}\mcq-studio.exe"; Tasks: desktopicon
[InstallDelete]
; Up to 0.5.1 the installer also put the candidate program (named "Player" up to 0.5.0): it goes
; with its shortcuts, last so that they go only with it. A candidate program that its own installer
; put has the same shortcuts and is left alone.
Type: files; Name: "{autoprograms}\MCQ Advanced Candidate.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{autodesktop}\MCQ Advanced Candidate.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{autoprograms}\MCQ Advanced Candidat.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{autodesktop}\MCQ Advanced Candidat.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{autoprograms}\MCQ Advanced Player.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{autodesktop}\MCQ Advanced Player.lnk"; Check: FileExists(ExpandConstant('{app}\mcq-player.exe'))
Type: files; Name: "{app}\mcq-player.exe"
