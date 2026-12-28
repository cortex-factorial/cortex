@echo off
title Cortex Harness
if not exist "%~dp0install.ps1" goto zipped
start "" powershell -NoProfile -ExecutionPolicy Bypass -STA -WindowStyle Hidden -File "%~dp0install.ps1"
exit /b 0
:zipped
echo.
echo   Unzip the whole folder first: right-click the zip and choose "Extract All".
echo   Then double-click install.cmd in the new folder.
echo.
pause
exit /b 1
