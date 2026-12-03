@echo off
rem Volumen in una cartella di prova tutta sua (confronto tra versioni,
rem docs/prestazioni/menu-regressione-analisi.md).
rem Impostazioni, file recenti, cataloghi, rapporti della diagnostica,
rem dati delle pagine (WebView2), registro e salvataggi automatici restano
rem nella cartella "dati" accanto a Volumen.exe: quelli di tutti i giorni
rem non vengono letti ne' scritti.
rem Uso: copiare questo file nella cartella dove e' stato estratto lo zip
rem di una versione, e avviare Volumen con un doppio clic su questo file.
set "QUI=%~dp0"
set "APPDATA=%QUI%dati\Roaming"
set "LOCALAPPDATA=%QUI%dati\Local"
set "TEMP=%QUI%dati\Temp"
set "TMP=%QUI%dati\Temp"
if not exist "%APPDATA%" mkdir "%APPDATA%"
if not exist "%LOCALAPPDATA%" mkdir "%LOCALAPPDATA%"
if not exist "%TEMP%" mkdir "%TEMP%"
start "" "%QUI%Volumen.exe"
