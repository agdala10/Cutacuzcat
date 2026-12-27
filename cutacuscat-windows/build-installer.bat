@echo off
echo Compilando Cutacuzcat...
cargo build --release
if errorlevel 1 exit /b 1
if not exist dist mkdir dist
copy /Y target\release\cutacuscat-windows.exe dist\Cutacuzcat.exe
echo.
echo Binario listo: dist\Cutacuzcat.exe
echo Para crear instalador: instala NSIS y ejecuta: "C:\Program Files (x86)\NSIS\makensis.exe" installer.nsi
