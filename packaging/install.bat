@echo off
rem Installs Relief for the current user, from the folder this script is in.
rem
rem   install.bat            the CLAP plugin, into %LOCALAPPDATA%\Programs\Common\CLAP
rem   install.bat vst3       the VST3 plugin, into %LOCALAPPDATA%\Programs\Common\VST3
rem   install.bat uninstall  removes both
rem
rem Double-clicking it installs the CLAP plugin. No administrator rights are needed: these are
rem the folders both formats define for one user. Close the host first, or the file may be in use.
rem Install only one of the two formats, or the host will list the plugin twice.
setlocal
set "here=%~dp0"
set "clap_dir=%LOCALAPPDATA%\Programs\Common\CLAP"
set "vst3_dir=%LOCALAPPDATA%\Programs\Common\VST3"
set "what=%~1"
if "%what%"=="" set "what=clap"
if /i "%what%"=="clap" goto clap
if /i "%what%"=="vst3" goto vst3
if /i "%what%"=="uninstall" goto uninstall
echo Usage: install.bat [clap^|vst3^|uninstall]
exit /b 2

:clap
if not exist "%here%Relief.clap" goto missing
if not exist "%clap_dir%" mkdir "%clap_dir%"
copy /Y "%here%Relief.clap" "%clap_dir%\Relief.clap" >nul
if errorlevel 1 goto failed
echo Installed %clap_dir%\Relief.clap
if exist "%vst3_dir%\Relief.vst3" echo Note: the VST3 plugin is installed too, the host may list the plugin twice.
goto done

:vst3
if not exist "%here%Relief.vst3" goto missing
if exist "%vst3_dir%\Relief.vst3" rmdir /S /Q "%vst3_dir%\Relief.vst3"
xcopy "%here%Relief.vst3" "%vst3_dir%\Relief.vst3\" /E /I /Y /Q >nul
if errorlevel 1 goto failed
echo Installed %vst3_dir%\Relief.vst3
if exist "%clap_dir%\Relief.clap" echo Note: the CLAP plugin is installed too, the host may list the plugin twice.
goto done

:uninstall
if exist "%clap_dir%\Relief.clap" del /Q "%clap_dir%\Relief.clap"
if exist "%vst3_dir%\Relief.vst3" rmdir /S /Q "%vst3_dir%\Relief.vst3"
echo Removed Relief from %clap_dir% and %vst3_dir%
goto end

:done
echo Now rescan the plugins in your host. If it does not find Relief, add the folder above to
echo the plugin locations of the host.
goto end

:missing
echo The plugin is not next to this script: unzip the whole archive first.
if "%~1"=="" pause
exit /b 1

:failed
echo The plugin could not be copied. Close the host and try again.
if "%~1"=="" pause
exit /b 1

:end
if "%~1"=="" pause
exit /b 0
