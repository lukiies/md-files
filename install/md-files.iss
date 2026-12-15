; Inno Setup script: the md-files Windows installer (per user, no admin).
;
; Installs mdread, md2html and md2docx to %LOCALAPPDATA%\Programs\md-files
; (the same place and the same registry entries as install-windows.ps1),
; with optional tasks: user PATH, Explorer right-click entries, mdread as
; the default program for .md/.markdown, and a Start menu shortcut.
; Uninstalling removes the files, the registry entries and the PATH entry.
;
; Built by CI for every v* tag (.github/workflows/build.yml):
;   ISCC.exe /DAppVersion=0.6.0 /DSourceDir=..\target\release install\md-files.iss
; Output: dist\md-files-<version>-setup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\target\release"
#endif

[Setup]
AppId={{8E3F2B6C-5D1A-4F7E-9C2B-6A4D3E1F0B97}
AppName=md-files
AppVersion={#AppVersion}
AppVerName=md-files {#AppVersion}
AppPublisher=Lukasz Robak
AppPublisherURL=https://github.com/lukiies/md-files
AppSupportURL=https://github.com/lukiies/md-files/issues
AppUpdatesURL=https://github.com/lukiies/md-files/releases
DefaultDirName={localappdata}\Programs\md-files
DisableDirPage=auto
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesEnvironment=yes
ChangesAssociations=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=md-files-{#AppVersion}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\mdread.exe
UninstallDisplayName=md-files {#AppVersion}
; Never close the user's running mdread windows on its own.
CloseApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"

[CustomMessages]
en.TaskGroup=Integration with Windows:
pl.TaskGroup=Integracja z Windows:
en.TaskPath=Add md-files to the PATH (mdread, md2html and md2docx in any terminal)
pl.TaskPath=Dodaj md-files do zmiennej PATH (mdread, md2html i md2docx w każdym terminalu)
en.TaskMenu=Explorer right-click entries for .md files: Open in mdread, Convert to HTML, Convert to Word
pl.TaskMenu=Pozycje w menu Eksploratora dla plików .md: Open in mdread, Convert to HTML, Convert to Word
en.TaskDefault=Open .md and .markdown files with mdread by default
pl.TaskDefault=Otwieraj pliki .md i .markdown domyślnie w mdread
en.TaskStart=Start menu shortcut for mdread
pl.TaskStart=Skrót do mdread w menu Start
en.PandocNote=md2docx (and "Convert to Word" in Explorer) needs pandoc: winget install --id JohnMacFarlane.Pandoc. Saving to Word from mdread does not.
pl.PandocNote=md2docx (i „Convert to Word” w Eksploratorze) wymaga programu pandoc: winget install --id JohnMacFarlane.Pandoc. Zapis do Worda z mdread go nie wymaga.

[Tasks]
Name: "path"; Description: "{cm:TaskPath}"; GroupDescription: "{cm:TaskGroup}"
Name: "contextmenu"; Description: "{cm:TaskMenu}"; GroupDescription: "{cm:TaskGroup}"
Name: "default"; Description: "{cm:TaskDefault}"; GroupDescription: "{cm:TaskGroup}"
Name: "startmenu"; Description: "{cm:TaskStart}"; GroupDescription: "{cm:TaskGroup}"

[Files]
Source: "{#SourceDir}\mdread.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\md2html.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\md2docx.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.pl.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.pl.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[UninstallDelete]
; mdread's WebView2 cache, created next to the program on first start.
Type: filesandordirs; Name: "{app}\mdread.exe.WebView2"

[Icons]
Name: "{userprograms}\mdread"; Filename: "{app}\mdread.exe"; Tasks: startmenu

[Registry]
; mdread's document type (progid), and mdread in "Open with" for .md/.markdown.
Root: HKCU; Subkey: "Software\Classes\mdfiles.mdread"; ValueType: string; ValueName: ""; ValueData: "Markdown Document"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\mdfiles.mdread\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\mdread.exe"",0"
Root: HKCU; Subkey: "Software\Classes\mdfiles.mdread\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\mdread.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\.md\OpenWithProgids"; ValueType: none; ValueName: "mdfiles.mdread"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.markdown\OpenWithProgids"; ValueType: none; ValueName: "mdfiles.mdread"; Flags: uninsdeletevalue
; mdread as the default program (Windows may still ask once to confirm).
Root: HKCU; Subkey: "Software\Classes\.md"; ValueType: string; ValueName: ""; ValueData: "mdfiles.mdread"; Tasks: default; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.markdown"; ValueType: string; ValueName: ""; ValueData: "mdfiles.mdread"; Tasks: default; Flags: uninsdeletevalue
; Explorer right-click entries (work whichever program owns the extension).
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.read"; ValueType: string; ValueName: ""; ValueData: "Open in mdread"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.read"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\mdread.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.read\command"; ValueType: string; ValueName: ""; ValueData: """{app}\mdread.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.tohtml"; ValueType: string; ValueName: ""; ValueData: "Convert to HTML (md2html)"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.tohtml"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md2html.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.tohtml\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md2html.exe"" --save ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.todocx"; ValueType: string; ValueName: ""; ValueData: "Convert to Word (md2docx)"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.todocx"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md2docx.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\mdfiles.todocx\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md2docx.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.read"; ValueType: string; ValueName: ""; ValueData: "Open in mdread"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.read"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\mdread.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.read\command"; ValueType: string; ValueName: ""; ValueData: """{app}\mdread.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.tohtml"; ValueType: string; ValueName: ""; ValueData: "Convert to HTML (md2html)"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.tohtml"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md2html.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.tohtml\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md2html.exe"" --save ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.todocx"; ValueType: string; ValueName: ""; ValueData: "Convert to Word (md2docx)"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.todocx"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\md2docx.exe"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.markdown\shell\mdfiles.todocx\command"; ValueType: string; ValueName: ""; ValueData: """{app}\md2docx.exe"" ""%1"""; Tasks: contextmenu

[Run]
Filename: "{app}\README.md"; Description: "README"; Flags: postinstall shellexec skipifsilent unchecked; Languages: en
Filename: "{app}\README.pl.md"; Description: "README"; Flags: postinstall shellexec skipifsilent unchecked; Languages: pl

[Code]
const
  EnvKey = 'Environment';

{ The user PATH as a list of entries, compared case-insensitively. }
function PathHas(Paths, Dir: string): Boolean;
begin
  Result := Pos(';' + Uppercase(Dir) + ';', ';' + Uppercase(Paths) + ';') > 0;
end;

procedure AddToPath(Dir: string);
var
  Paths: string;
begin
  if not RegQueryStringValue(HKCU, EnvKey, 'Path', Paths) then
    Paths := '';
  if PathHas(Paths, Dir) then
    exit;
  if (Paths <> '') and (Copy(Paths, Length(Paths), 1) <> ';') then
    Paths := Paths + ';';
  RegWriteExpandStringValue(HKCU, EnvKey, 'Path', Paths + Dir);
end;

procedure RemoveFromPath(Dir: string);
var
  Paths, Rest, Entry, Kept: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKCU, EnvKey, 'Path', Paths) then
    exit;
  Rest := Paths + ';';
  Kept := '';
  repeat
    P := Pos(';', Rest);
    Entry := Copy(Rest, 1, P - 1);
    Rest := Copy(Rest, P + 1, Length(Rest));
    if (Entry <> '') and (CompareText(Entry, Dir) <> 0) then
    begin
      if Kept <> '' then
        Kept := Kept + ';';
      Kept := Kept + Entry;
    end;
  until Rest = '';
  if Kept <> Paths then
    RegWriteExpandStringValue(HKCU, EnvKey, 'Path', Kept);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('path') then
    AddToPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromPath(ExpandConstant('{app}'));
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo,
  MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  Result := MemoDirInfo + NewLine + NewLine + MemoTasksInfo + NewLine + NewLine + CustomMessage('PandocNote');
end;
