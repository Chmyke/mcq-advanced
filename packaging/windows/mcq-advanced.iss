; Windows installers of the desktop programs, from this one script:
; - the teacher's (default): the Studio, to write, publish and correct, and the candidate program;
; - the candidate's (ISCC /DCandidate): the candidate program alone, to take a paper.
; Built by tools/package-windows.ps1, which passes the version: ISCC /DAppVersion=x.y.z
; Per-user install, no administrator rights. Keep this file pure ASCII.
#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=x.y.z
#endif
#ifdef Candidate
  #define Id "{{8E3A1C57-4B2F-4D90-A6E8-2F7C9B1D5E64}"
  #define Name "MCQ Advanced Candidate"
  #define Folder "MCQ Advanced Candidate"
  #define Icon "mcq-candidate"
  #define Main "mcq-player.exe"
  #define Output "MCQ-Advanced-Candidate-Setup-"
#else
  #define Id "{{5B0F3C8E-2D4A-4E61-9B7A-6C1E8F2A9D43}"
  #define Name "MCQ Advanced"
  #define Folder "MCQ Advanced"
  #define Icon "mcq-studio"
  #define Main "mcq-studio.exe"
  #define Output "MCQ-Advanced-Setup-"
#endif
[Setup]
AppId={#Id}
AppName={#Name}
AppVersion={#AppVersion}
AppPublisher=Mickael Mancini
AppPublisherURL=https://mickaelmancini.com/mcq-advanced/
AppSupportURL=https://github.com/Chmyke/mcq-advanced
DefaultDirName={localappdata}\Programs\{#Folder}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
SetupIconFile=..\icons\{#Icon}.ico
UninstallDisplayIcon={app}\{#Main}
Compression=lzma2
SolidCompression=yes
OutputDir=..\..\target\dist
OutputBaseFilename={#Output}{#AppVersion}
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
[CustomMessages]
; The candidate program's shortcut, in the student's language.
english.CandidateName=MCQ Advanced Candidate
french.CandidateName=MCQ Advanced Candidat
[Files]
#ifndef Candidate
Source: "..\..\target\release\mcq-studio.exe"; DestDir: "{app}"; Flags: ignoreversion
#endif
Source: "..\..\target\release\mcq-player.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
[Icons]
#ifndef Candidate
Name: "{autoprograms}\MCQ Advanced Studio"; Filename: "{app}\mcq-studio.exe"
Name: "{autodesktop}\MCQ Advanced Studio"; Filename: "{app}\mcq-studio.exe"; Tasks: desktopicon
#endif
Name: "{autoprograms}\{cm:CandidateName}"; Filename: "{app}\mcq-player.exe"
Name: "{autodesktop}\{cm:CandidateName}"; Filename: "{app}\mcq-player.exe"; Tasks: desktopicon
#ifndef Candidate
[InstallDelete]
; The candidate program was named "Player" up to 0.5.0: the teacher's installer, which installed
; it, removes its old shortcuts. The candidate's installer never touches the teacher's install.
Type: files; Name: "{autoprograms}\MCQ Advanced Player.lnk"
Type: files; Name: "{autodesktop}\MCQ Advanced Player.lnk"
#endif
