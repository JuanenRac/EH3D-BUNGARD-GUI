@echo off
rem PRETTY_RUN_BEGIN
set "NOPAUSE=1"
if not defined PRETTY_MODE set "PRETTY_MODE=build"
set "PRETTY_PY=python"
where py >nul 2>&1 && set "PRETTY_PY=py -3"
if not defined PRETTY_RUN if exist "%~dp0tools\pretty_run.py" (
    set "PRETTY_RUN=1"
    %PRETTY_PY% "%~dp0tools\pretty_run.py" --wrap --mode %PRETTY_MODE% -- cmd /d /c "%~f0" %*
    exit /b
)
rem PRETTY_RUN_END
rem Builds the window (release). The window needs the sibling folders EH3D-DRILLPRO, EH3D-ROUTEPRO and EH3D-COMMON.
cd /d "%~dp0"
call cargo build --release --features gui
set "BUILD_RC=%ERRORLEVEL%"
if not defined NOPAUSE pause
exit /b %BUILD_RC%
