@echo off
rem Starts the client; see play.ps1 for the server address and the cache.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0play.ps1" %*
if errorlevel 1 pause
