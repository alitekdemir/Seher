; Seher'in Windows kurulumu (Inno Setup 6.4 ya da sonrası).
;   ISCC /DSurum=2.4.0 /DExe=..\target\release\Seher.exe kurulum\seher.iss
; Yönetici izni istemez; programı kullanıcının kendi klasörüne koyar.

#ifndef Surum
  #error /DSurum=x.y.z gerekli
#endif
#ifndef Exe
  #define Exe "..\target\release\Seher.exe"
#endif

[Setup]
AppId=Seher
AppName=Seher
AppVersion={#Surum}
AppVerName=Seher
AppPublisher=Seher
AppPublisherURL=https://github.com/alitekdemir/Seher
AppSupportURL=https://github.com/alitekdemir/Seher/issues
VersionInfoVersion={#Surum}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={localappdata}\Programs\Seher
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
DisableFinishedPage=yes
CloseApplications=no
OutputDir=cikti
OutputBaseFilename=Seher-Setup-x64-{#Surum}
SetupIconFile=..\seher.ico
UninstallDisplayIcon={app}\Seher.exe
WizardStyle=modern
WizardSmallImageFile=simge-55.bmp,simge-110.bmp
Compression=lzma2/max
SolidCompression=yes

[Languages]
Name: tr; MessagesFile: "compiler:Languages\Turkish.isl"

[Messages]
tr.WizardSelectTasks=Seher'i kur
tr.SelectTasksDesc=Namaz vaktine kalan süreyi gösteren küçük widget.
tr.SelectTasksLabel2=Seher kendi kullanıcı klasörüne kurulur ve Başlat menüsüne eklenir. İstediklerini işaretli bırakıp Kur'a tıkla.

[Tasks]
Name: masaustu; Description: "Masaüstüne kısayol koy"
Name: baslangic; Description: "Bilgisayar açılınca başlat"

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "Seher.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Seher"; Filename: "{app}\Seher.exe"
Name: "{userdesktop}\Seher"; Filename: "{app}\Seher.exe"; Tasks: masaustu

[Registry]
; Ayarlardaki "Bilgisayarla birlikte başlat" ile aynı kayıt.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Seher"; ValueData: """{app}\Seher.exe"""; Tasks: baslangic
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Seher"; Flags: deletevalue; Tasks: not baslangic

[Run]
Filename: "{app}\Seher.exe"; Flags: nowait skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\seher.log"
Type: files; Name: "{app}\seher.lock"
Type: files; Name: "{app}\Seher.eski"
Type: files; Name: "{app}\Seher.yeni"

[Code]
const
  BaslangicYolu = 'Software\Microsoft\Windows\CurrentVersion\Run';

{ Çalışan Seher kendini kapatır; kapanması beklenir. }
procedure SeheriKapat;
var
  Kod: Integer;
begin
  if FileExists(ExpandConstant('{app}\Seher.exe')) then
    Exec(ExpandConstant('{app}\Seher.exe'), '--kapat', '', SW_HIDE, ewWaitUntilTerminated, Kod);
end;

{ Tek sayfa olduğu için düğmede "Sonraki" yerine "Kur" yazar. }
procedure CurPageChanged(Sayfa: Integer);
begin
  if Sayfa = wpSelectTasks then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  SeheriKapat;
  Result := '';
end;

procedure CurUninstallStepChanged(Adim: TUninstallStep);
var
  Kayit: String;
begin
  if Adim = usUninstall then
    SeheriKapat;
  if Adim <> usPostUninstall then
    Exit;
  { Kayıt, taşınabilir başka bir Seher'e aitse ona dokunulmaz. }
  if RegQueryStringValue(HKCU, BaslangicYolu, 'Seher', Kayit) then
    if CompareText(RemoveQuotes(Kayit), ExpandConstant('{app}\Seher.exe')) = 0 then
      RegDeleteValue(HKCU, BaslangicYolu, 'Seher');
  if DirExists(ExpandConstant('{app}')) then
    if SuppressibleMsgBox('Ayarların ve eklediğin sesler de silinsin mi?' + #13#10#13#10 +
        'Hayır dersen Seher''i yeniden kurunca kaldığın yerden devam edersin.',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(ExpandConstant('{app}'), True, True, True);
end;
