@echo off
rem Vuuut control script for Windows.
rem   run start / stop / restart / status / build / upgrade / rebuild / test / log / seed-languages
rem
rem Everything lives in run.ps1 next to this file. This wrapper only gets it
rem past a default execution policy, which refuses to run a .ps1 directly.
rem After Ctrl+C (in `run log` or `run test`) cmd asks "Terminate batch job
rem (Y/N)?" -- that is cmd, not the script. Answer Y.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0run.ps1" %*
exit /b %ERRORLEVEL%
