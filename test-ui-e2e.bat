@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\test-ui-e2e.ps1" %*
exit /b %ERRORLEVEL%
