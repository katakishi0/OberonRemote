; Oberon Remote Extended - Rust edition (Windows x64 installer)
; Built by .github/workflows/oberon-extended-rust.yml after `cargo build --release`.
#define ProductName "Oberon Remote Extended (Rust)"
#ifndef ProductVersion
  #define ProductVersion "1.2.0"
#endif

[Setup]
AppId={{9B1F4C2E-5D7A-4E36-9C1B-7A2E6F0D3A51}
AppName={#ProductName}
AppVersion={#ProductVersion}
AppVerName={#ProductName} {#ProductVersion}
AppPublisher=katakishi0
AppPublisherURL=https://github.com/katakishi0/OberonRemote
AppSupportURL=https://github.com/katakishi0/OberonRemote/issues
AppUpdatesURL=https://github.com/katakishi0/OberonRemote/releases
DefaultDirName={localappdata}\Programs\Oberon Extended Rust
DefaultGroupName=Oberon Extended Rust
DisableProgramGroupPage=yes
OutputDir=..\artifacts\Installer
OutputBaseFilename=Oberon_Extended_Rust_Setup_Windows_x64
SetupIconFile=..\assets\oberon-extended.ico
UninstallDisplayIcon={app}\Oberon.Extended.exe
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
LicenseFile=..\..\LICENSE
ShowLanguageDialog=no
CloseApplications=yes
RestartApplications=no
ChangesAssociations=no
ChangesEnvironment=no
SetupLogging=yes
MinVersion=10.0

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\artifacts\OberonExtended\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Oberon Remote Extended (Rust)"; Filename: "{app}\Oberon.Extended.exe"
Name: "{group}\{cm:UninstallProgram,Oberon Remote Extended (Rust)}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Oberon Remote Extended (Rust)"; Filename: "{app}\Oberon.Extended.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Oberon.Extended.exe"; Description: "{cm:LaunchProgram,Oberon Remote Extended (Rust)}"; Flags: nowait postinstall skipifsilent
