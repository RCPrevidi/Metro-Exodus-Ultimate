@echo off
rem Starts Metro Exodus VR with Metro Exodus Ultimate. Nothing is installed: the two XR_ lines below tell the VR loader,
rem for this one start only, to load the add-on next to this file. Start the mod the usual way and the add-on is not there.
rem
rem It starts version 0.9.4 of the mod itself, not MetroExodusVR.exe: that one looks for updates first, and a newer mod
rem would make the add-on stand down.
rem
rem "Metro Exodus Ultimate.cmd" /find   only prints what it finds and starts nothing.
setlocal DisableDelayedExpansion
set "MOD="
set "GAME="
set "FIND="
if /i "%~1"=="/find" set "FIND=1"

if not exist "%~dp0MetroExodusUltimate.dll" goto :not_unzipped
if not exist "%~dp0XR_APILAYER_NISHIRASU_metro_exodus_ultimate.json" goto :not_unzipped

rem 1. this folder sits in the mod's folder or in the game's ("Extract all" makes one folder more)
call :look "%~dp0."
call :look "%~dp0.."
call :look "%~dp0..\.."
call :look "%~dp0..\MetroExodusVR"
rem 2. Steam's folder from the registry, and every library it knows
if not defined MOD for /f "usebackq delims=" %%L in (`powershell -NoProfile -ExecutionPolicy Bypass -Command "$s=@(); foreach($k in 'HKCU:\Software\Valve\Steam','HKLM:\SOFTWARE\WOW6432Node\Valve\Steam','HKLM:\SOFTWARE\Valve\Steam'){ $p=Get-ItemProperty $k -ErrorAction SilentlyContinue; if($p.SteamPath){$s+=$p.SteamPath}; if($p.InstallPath){$s+=$p.InstallPath} }; $o=foreach($d in $s){ $d=$d.Replace('/','\').TrimEnd('\'); $d; $v=$d+'\steamapps\libraryfolders.vdf'; if(Test-Path -LiteralPath $v){ foreach($m in [regex]::Matches([IO.File]::ReadAllText($v),'\x22path\x22\s+\x22([^\x22]+)\x22')){ $m.Groups[1].Value.Replace('\\','\').TrimEnd('\') } } }; $o | Sort-Object -Unique"`) do call :library "%%L"
rem 3. Steam's usual place
if not defined MOD call :library "%ProgramFiles(x86)%\Steam"

if not defined MOD goto :no_mod

set "XR_API_LAYER_PATH=%~dp0."
set "XR_ENABLE_API_LAYERS=XR_APILAYER_NISHIRASU_metro_exodus_ultimate"
rem (tests only: one more layer, which keeps the real saves out of reach, and arguments for the mod)
if defined METROVR_TEST_LAYER_PATH set "XR_API_LAYER_PATH=%METROVR_TEST_LAYER_PATH%;%XR_API_LAYER_PATH%"
if defined METROVR_TEST_LAYER set "XR_ENABLE_API_LAYERS=%METROVR_TEST_LAYER%;%XR_ENABLE_API_LAYERS%"

if defined FIND goto :found
cd /d "%MOD%"
start "" "%MOD%\MetroExodusVR-launcher.exe" %METROVR_TEST_ARGS%
exit /b 0

:found
echo.
echo  Mod 0.9.4:  "%MOD%"
if defined GAME echo  Game:       "%GAME%"
if not defined GAME echo  Game:       not looked for, the mod finds it by itself
echo  Would set:  "XR_API_LAYER_PATH=%XR_API_LAYER_PATH%"
echo              "XR_ENABLE_API_LAYERS=%XR_ENABLE_API_LAYERS%"
echo  Would run:  "%MOD%\MetroExodusVR-launcher.exe" %METROVR_TEST_ARGS%
echo  Nothing was started.
exit /b 0

:no_mod
echo.
if defined GAME echo  Metro Exodus is here, but version 0.9.4 of the VR mod is not:
if defined GAME echo    "%GAME%"
if not defined GAME echo  Neither version 0.9.4 of the VR mod nor Metro Exodus was found.
echo.
echo  This add-on works with MetroExodusVR 0.9.4 only. Get it here:
echo    https://github.com/RippeR37/MetroExodusVR/releases/tag/v0.9.4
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

rem a Steam library: is the game in it, and the mod in the game's folder?
:library
set "LIB=%~1\steamapps\common\Metro Exodus"
call :look "%LIB%"
call :look "%LIB%\MetroExodusVR"
exit /b 0

rem one folder: the first with version 0.9.4 of the mod in it counts
:look
if defined FIND echo  looked in "%~f1"
if not defined GAME if exist "%~f1\MetroExodus.exe" set "GAME=%~f1"
if defined MOD exit /b 0
if not exist "%~f1\versions\0.9.4\MetroExodusVR-launcher.exe" exit /b 0
if not exist "%~f1\versions\0.9.4\MetroExodusVR.dll" exit /b 0
set "MOD=%~f1\versions\0.9.4"
exit /b 0
