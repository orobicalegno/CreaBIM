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

- `prova.js` con `SIMULA_BORDI=1`: i riquadri dei menu con lo spazio
  interno che il rapporto di formato 5 indica per WebView2 158 a 150%
  (H − 4/3 invece di H − 2: un bordo di un solo pixel fisico). È una
  **simulazione** in Chromium, non WebView2: riproduce la crescita di un
  punto a giro; non riproduce il punto in cui WebView2 si ferma.
  ```
  SIMULA_BORDI=1 node prova.js stati-dei-menu.json ../../../../crates/creabim-app/ui 1.5
  ```

Uscite del 3/12/2026: `../../misure-grezze/menu-ciclo-misure-chromium.txt`
e `../../misure-grezze/menu-simulazione-bordi-webview2.txt`.
Analisi: `../../menu-regressione-analisi.md`.
