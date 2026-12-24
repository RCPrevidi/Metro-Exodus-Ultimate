@echo off
setlocal DisableDelayedExpansion
set "MOD="
set "MODV="
set "GAME="
set "FIND="
set "HERE=%~dp0"
if /i "%~1"=="/find" set "FIND=1"

if not exist "%~dp0MetroExodusUltimate.dll" goto :not_unzipped
if not exist "%~dp0XR_APILAYER_NISHIRASU_metro_exodus_ultimate.json" goto :not_unzipped
if not exist "%~dp0MODS.txt" goto :not_unzipped

call :look "%~dp0."
call :look "%~dp0.."
call :look "%~dp0..\.."
call :look "%~dp0..\MetroExodusVR"
if not defined MOD for /f "usebackq delims=" %%L in (`powershell -NoProfile -ExecutionPolicy Bypass -Command "$s=@(); foreach($k in 'HKCU:\Software\Valve\Steam','HKLM:\SOFTWARE\WOW6432Node\Valve\Steam','HKLM:\SOFTWARE\Valve\Steam'){ $p=Get-ItemProperty $k -ErrorAction SilentlyContinue; if($p.SteamPath){$s+=$p.SteamPath}; if($p.InstallPath){$s+=$p.InstallPath} }; $o=foreach($d in $s){ $d=$d.Replace('/','\').TrimEnd('\'); $d; $v=$d+'\steamapps\libraryfolders.vdf'; if(Test-Path -LiteralPath $v){ foreach($m in [regex]::Matches([IO.File]::ReadAllText($v),'\x22path\x22\s+\x22([^\x22]+)\x22')){ $m.Groups[1].Value.Replace('\\','\').TrimEnd('\') } } }; $o | Sort-Object -Unique"`) do call :library "%%L"
if not defined MOD call :library "%ProgramFiles(x86)%\Steam"

if not defined MOD goto :no_mod

set "XR_API_LAYER_PATH=%~dp0."
set "XR_ENABLE_API_LAYERS=XR_APILAYER_NISHIRASU_metro_exodus_ultimate"
if defined METROVR_TEST_LAYER_PATH set "XR_API_LAYER_PATH=%METROVR_TEST_LAYER_PATH%;%XR_API_LAYER_PATH%"
if defined METROVR_TEST_LAYER set "XR_ENABLE_API_LAYERS=%METROVR_TEST_LAYER%;%XR_ENABLE_API_LAYERS%"

if defined FIND goto :found
if not defined METROVR_TEST_ARGS if exist "%~dp0MetroExodusUltimate-updater.exe" (
  "%~dp0MetroExodusUltimate-updater.exe" --mod "%MOD%"
  if errorlevel 10 (
    if exist "%~f0.new" move /y "%~f0.new" "%~f0" >nul
    "%~f0" %*
    exit /b
  )
)
cd /d "%MOD%"
start "" "%MOD%\MetroExodusVR-launcher.exe" %METROVR_TEST_ARGS%
exit /b 0

:found
echo.
echo  Mod %MODV%:  "%MOD%"
if defined GAME echo  Game:       "%GAME%"
if not defined GAME echo  Game:       not looked for, the mod finds it by itself
echo  Would set:  "XR_API_LAYER_PATH=%XR_API_LAYER_PATH%"
echo              "XR_ENABLE_API_LAYERS=%XR_ENABLE_API_LAYERS%"
echo  Would run:  "%MOD%\MetroExodusVR-launcher.exe" %METROVR_TEST_ARGS%
echo  Nothing was started.
exit /b 0

:no_mod
echo.
if defined GAME echo  Metro Exodus is here, but no version of the VR mod that this add-on works with:
if defined GAME echo    "%GAME%"
if not defined GAME echo  Neither a version of the VR mod that this add-on works with nor Metro Exodus was found.
echo.
echo  This add-on works with these versions of MetroExodusVR:
for /f "usebackq eol=# tokens=1" %%V in ("%HERE%MODS.txt") do echo    %%V
echo  Get one here: https://github.com/RippeR37/MetroExodusVR/releases
echo  Then put this whole folder into the folder that holds MetroExodusVR.exe, and start this file again.
echo.
if not defined FIND pause
exit /b 1

:not_unzipped
echo.
echo  Files of Metro Exodus Ultimate are missing next to this one. Unzip the whole folder first, then start it from there.
echo.
if not defined FIND pause
exit /b 1

:library
set "LIB=%~1\steamapps\common\Metro Exodus"
call :look "%LIB%"
call :look "%LIB%\MetroExodusVR"
exit /b 0

:look
if defined FIND echo  looked in "%~f1"
if not defined GAME if exist "%~f1\MetroExodus.exe" set "GAME=%~f1"
if defined MOD exit /b 0
set "FOUND="
for /f "usebackq eol=# tokens=1" %%V in ("%HERE%MODS.txt") do if exist "%~f1\versions\%%V\MetroExodusVR-launcher.exe" if exist "%~f1\versions\%%V\MetroExodusVR.dll" set "FOUND=%%V"
if not defined FOUND exit /b 0
set "MODV=%FOUND%"
set "MOD=%~f1\versions\%FOUND%"
exit /b 0
