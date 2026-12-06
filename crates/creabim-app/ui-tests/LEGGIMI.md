# Test delle pagine dei menu (Chromium)

`menu-sizes.test.js` controlla che le pagine dei menu chiedano a Volumen
una misura stabile: al massimo 3 richieste per apertura, per sottomenu e
per tasto nella tavolozza; nessuna richiesta nuova quando il pannello è
già alla misura chiesta; nessun menu tagliato; la tavolozza che segue la
sua lista. Menu della barra con tutti i sottomenu, un menu contestuale
che si apre verso l'alto, la tavolozza; scale 1, 1,25, 1,5, 1,75 e 2;
schermo 4K e schermo piccolo (con barre di scorrimento); ogni menu
aperto tre volte.

Gira due volte: con i bordi come li disegna Chromium e con i bordi come
WebView2 158 sembrava disegnarli a 150% sul PC dell'utente (3/12/2026).
Questo secondo caso è **simulato**: non è WebView2. Il vero WebView2 si
prova solo sul PC dell'utente (`docs/prestazioni/collaudo.md`).

`menus.json`: gli stati dei menu della barra come Volumen li manda alla
pagina (Starter house, commit 2b3ff4d).

```bash
npm ci
npx playwright install chromium
npm test
```

Il test gira nella CI (job "Menu pages"). Analisi:
`docs/prestazioni/menu-regressione-analisi.md`.
