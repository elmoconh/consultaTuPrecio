#define ProjectRoot ".."

[Setup]
AppId={{7816C149-2F9A-4C5B-8CB0-BE472C16B193}
AppName=Consulta de precios
AppVersion=1.0.0
DefaultDirName={localappdata}\Programs\ConsultaTuPrecio
DefaultGroupName=Consulta de precios
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
OutputDir=output
OutputBaseFilename=ConsultaDePrecios-Setup
UninstallDisplayIcon={app}\api.exe
SetupLogging=yes

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"

[Dirs]
Name: "{localappdata}\ConsultaTuPrecio"; Flags: uninsneveruninstall

[Files]
Source: "{#ProjectRoot}\backend\target\release\api.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\frontend\dist\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#ProjectRoot}\data.json"; DestDir: "{localappdata}\ConsultaTuPrecio"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "{#ProjectRoot}\etiquetas.json"; DestDir: "{localappdata}\ConsultaTuPrecio"; Flags: onlyifdoesntexist uninsneveruninstall

[Icons]
Name: "{autoprograms}\Consulta de precios"; Filename: "{app}\api.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Consulta de precios"; Filename: "{app}\api.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\api.exe"; Description: "Iniciar Consulta de precios"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
