@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
echo === Parsel (Rust) derleniyor ===
where cargo >nul 2>nul || (
  echo Rust bulunamadi. https://rustup.rs adresinden kurun ve tekrar deneyin.
  pause & exit /b 1
)
cargo build --release || goto :err
if not exist dist mkdir dist
copy /y target\release\parsel.exe dist\ >nul
copy /y target\release\parsel-cli.exe dist\ >nul
echo.
echo Program hazir: dist\parsel.exe  ve  dist\parsel-cli.exe
set ISCC=
where iscc >nul 2>nul && set ISCC=iscc
if not defined ISCC if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set ISCC="%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if defined ISCC (
  %ISCC% installer.iss && echo Kurulum dosyasi: Output\Parsel-Setup.exe
) else (
  echo Kurulum dosyasi icin Inno Setup 6 kurun: https://jrsoftware.org/isdl.php
)
pause
exit /b 0
:err
echo HATA: derleme basarisiz.
pause
exit /b 1
