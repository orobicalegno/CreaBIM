# Prove isolate del ciclo di misura dei menu

Mai parte del programma. Usano la vera pagina dei menu (`ui/app.css`,
`ui/icons.js`, `ui/app.js`) in Chromium, attraverso Playwright.

- `stati-dei-menu.json`: gli stati dei menu della barra come Volumen li
  manda alla pagina, ricavati dalla Starter house al commit 2b3ff4d.
- `prova.js`: la pagina in un riquadro che fa la parte di Volumen
  (`popup_size`, posizione, arrotondamento ai pixel fisici, una nuova
  collocazione solo se il rettangolo cambia). Conta le richieste di misura
  con il menu fermo e col puntatore sulle voci.
  ```
  node prova.js stati-dei-menu.json ../../../../crates/creabim-app/ui 1,1.25,1.5
  ```
- `retroazione.js`: cambia a mano l'altezza del riquadro del menu e
  controlla se la misura chiesta la segue.
  ```
  node retroazione.js stati-dei-menu.json ../../../../crates/creabim-app/ui menu:File 1.5
  ```

Uscite del 3/12/2026: `../../misure-grezze/menu-ciclo-misure-chromium.txt`.
Analisi: `../../menu-regressione-analisi.md`.
