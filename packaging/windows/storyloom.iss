; The Windows installer, for Inno Setup 6.3 or later. package.ps1 calls it with the version,
; the folder with the finished files and the folder for the result.
; It installs for one person without administrator rights and connects .loom and .loomedit files.

[Setup]
AppId={{6E0B4D3C-6E0B-4C57-9A43-9B5B1B0E5D21}
AppName=StoryLoom
AppVersion={#Version}
AppVerName=StoryLoom {#Version}
AppPublisher=Ugur Yagmur
VersionInfoVersion={#Version}
DefaultDirName={autopf}\StoryLoom
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
ChangesAssociations=yes
SetupIconFile={#Root}\assets\brand\storyloom.ico
UninstallDisplayIcon={app}\StoryLoom.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir={#Out}
OutputBaseFilename=StoryLoom-windows-x64-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#Files}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\StoryLoom"; Filename: "{app}\StoryLoom.exe"
Name: "{autodesktop}\StoryLoom"; Filename: "{app}\StoryLoom.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.loom"; ValueType: string; ValueData: "StoryLoom.Book"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.loom\OpenWithProgids"; ValueType: string; ValueName: "StoryLoom.Book"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\StoryLoom.Book"; ValueType: string; ValueData: "StoryLoom book"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\StoryLoom.Book\DefaultIcon"; ValueType: string; ValueData: "{app}\StoryLoom.exe,0"
Root: HKA; Subkey: "Software\Classes\StoryLoom.Book\shell\open\command"; ValueType: string; ValueData: """{app}\StoryLoom.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.loomedit"; ValueType: string; ValueData: "StoryLoom.EditingCopy"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.loomedit\OpenWithProgids"; ValueType: string; ValueName: "StoryLoom.EditingCopy"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\StoryLoom.EditingCopy"; ValueType: string; ValueData: "StoryLoom editing copy"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\StoryLoom.EditingCopy\DefaultIcon"; ValueType: string; ValueData: "{app}\StoryLoom.exe,0"
Root: HKA; Subkey: "Software\Classes\StoryLoom.EditingCopy\shell\open\command"; ValueType: string; ValueData: """{app}\StoryLoom.exe"" ""%1"""

[Run]
Filename: "{app}\StoryLoom.exe"; Description: "{cm:LaunchProgram,StoryLoom}"; Flags: nowait postinstall skipifsilent
