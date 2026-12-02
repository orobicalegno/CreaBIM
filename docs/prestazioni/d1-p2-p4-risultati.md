# Correzione della diagnostica, P-2 e P-4 (1–2/12/2026)

| Intervento | Commit | Misurato prima → dopo |
|---|---|---|
| D-1 correzione della diagnostica (formato 3) | `293f841` | sui rapporti dell'utente |
| P-2 selezione e snap a ricerca diretta | `b3da22d`, `c41b662` | `9f787d0` → `c41b662` |
| P-4 calcoli dell'interfaccia solo quando servono | `dbb88f0` | `c41b662` → `dbb88f0` |

Macchina di sviluppo (macchina virtuale a 4 thread, senza GPU), build
`fast`, schermo simulato 3840×2160 con scala 1,5, tutti i banchi
(`bench_`), stesse condizioni. Tempi solo CPU, mediana per fotogramma.
Tutti i banchi verificano anche la correttezza (Esc, Annulla, Ripeti,
elementi spostati, ospiti, giunzioni). CSV in [misure/](misure/); il
confronto si rifà con `python3 prove/confronta-banchi.py prima.csv
dopo.csv`.

## D-1: la diagnostica

Lo stato "Sposta scelto da un pulsante, in attesa che il puntatore entri in
una vista" contava come trascinamento (formato 2). Ora è "comando in
attesa"; una selezione a finestra trascinata è trascinamento (formato 3,
[diagnostica-formati.md](diagnostica-formati.md)). Sui rapporti
dell'utente del 1/12 il trascinamento di Sposta dà 43,7 e 28,0 FPS reali
(il riepilogo di formato 2 diceva 44,8 e 32,1). Il test
`the_diagnostics_give_every_command_its_phases` controlla Sposta, Ruota,
muro, maniglia, Duplica e selezione a finestra; con la classificazione
vecchia fallisce.

## P-2: selezione e snap

**Errore di misura trovato e corretto:** la prima misura dopo il P-2
(`b3da22d`, conservata come
`misure/20261201-dopo-p2-b3da22d-misura-falsata-dal-controllo-di-test.csv`)
dava la ricerca degli snap più lenta di prima. Un controllo dei test,
compilato anche nei banchi, rifaceva la ricerca nella lista. Corretto in
`c41b662`; la misura valida è quella di `c41b662`. Il programma
distribuito non ha mai avuto quel controllo.

| Caso | Ricerca snap | Vista 2D | Fotogramma |
|---|---|---|---|
| 640 linee su 10.640, OSNAP acceso | 14,2 → 1,2 ms | 48,1 → 11,6 ms | 177 → 156 ms |
| 10.000 linee su 10.640, OSNAP acceso | 149 → 1,4 ms | 454 → 44 ms | 599 → 184 ms |
| 10.000 linee su 10.640, OSNAP spento | 55 → 0,9 ms | 255 → 36 ms | 390 → 183 ms |
| 1.000 polilinee, OSNAP acceso | 10,7 → 0,7 ms | 35,8 → 7,7 ms | 64 → 34 ms |
| 640 linee, progetto vuoto, OSNAP acceso | 0,33 → 0,04 ms | 2,3 → 1,4 ms | 4,7 → 3,9 ms |
| Muri con porte e finestre, OSNAP acceso | 0,65 → 0,27 ms | 4,1 → 2,7 ms | 39,8 → 33,8 ms |
| Progetto grande, tutto il piano, OSNAP acceso | 207 → 6,8 ms | 666 → 89 ms | 18,0 → 15,0 s |

## P-4: calcoli dell'interfaccia

| Caso | Colonna di destra | Fotogramma |
|---|---|---|
| Muri con porte e finestre (35), OSNAP spento | 15,2 → 2,4 ms | 35,2 → 20,6 ms |
| Gruppo misto BIM (130), OSNAP spento | 15,1 → 2,5 ms | 35,6 → 22,1 ms |
| Rotazione del gruppo misto | 16,2 → 2,5 ms | 41,6 → 23,9 ms |
| Progetto grande, tutto il piano (3.250) | 6.744 → 42 ms | 15,3 → 8,5 s |
| Linee, solai e coperture, muri semplici | invariata (0,2–2,5 ms) | invariato entro il rumore |

## Collaudo dell'utente (2/12/2026, Windows, anteprima c31149e)

Rapporti `rapporti-utente/20261202-*-p2p4-*` (formato 3), trascinamento di
Sposta col mouse in movimento:

| 640 linee | 30/11 | 1/12 (P-1) | 2/12 (P-2, P-4) |
|---|---|---|---|
| OSNAP spento: latenza interna mediana / FPS reali | 46,6 ms / 20,6 | 21,7 ms / 43,7 | 16,6 ms / 56,3 |
| OSNAP acceso: latenza interna mediana / FPS reali | 60,3 ms / 16,1 | 34,8 ms / 27,4 | 18,5 ms / 52,2 |

Per fotogramma (spento / acceso): vista 2D 5,5 / 7,2 ms (ricerca snap
0,5 / 1,4), pianta ricostruita 5,1, menu e barre 2,4 / 2,6 (colonna di
sinistra 1,7 / 1,9), modifica 1,7 / 1,4, colonna di destra 0,3 / 0,4,
esclusione snap 0,05.

Tutte le prove del 2/12, isolando il trascinamento di Sposta a selezione
costante (`prove/analisi-rapporti/trascinamento_a_selezione_costante.py`,
uscita in `misure-grezze/10-trascinamento-a-selezione-costante-rapporti-utente.txt`):

| Prova | Selezionati | Latenza interna (mediana / p95) | FPS reali | Interfaccia | Vista 2D | Pianta ricostruita | Modifica | Colonna destra | Menu e barre (sinistra) |
|---|---|---|---|---|---|---|---|---|---|
| 640 linee, OSNAP spento | 640 | 16,7 / 18,4 ms | 56,1 | 14,5 | 5,5 | 5,1 | 1,7 | 0,3 | 2,4 (1,7) |
| 640 linee, OSNAP acceso | 640 | 18,6 / 20,6 ms | 51,8 | 16,5 | 7,3 | 5,1 | 1,4 | 0,4 | 2,7 (1,9) |
| Muri con porte e finestre, spento | 188 | 26,4 / 28,1 ms | 36,8 | 24,7 | 1,8 | 15,8 | 0,2 | 1,5 | 4,7 (3,9) |
| Muri con porte e finestre, acceso | 188 | 26,8 / 28,5 ms | 36,1 | 25,0 | 2,5 | 15,7 | 0,2 | 1,6 | 4,4 (3,7) |
| Casa + 10.000 linee, spento | 10.188 | 173,2 / 184,6 ms | 5,7 | 168,6 | 36,9 | 101,5 | 24,8 | 3,0 | 25,7 (24,7) |
| Casa + 10.000 linee, acceso | 10.188 | 181,7 / 197,1 ms | 5,5 | 176,6 | 44,5 | 101,9 | 29,2 | 3,2 | 28,7 (27,7) |

Note:
- Con 10.188 elementi il riepilogo del rapporto dava 7,9 FPS: contava anche
  fotogrammi in cui la selezione stava cambiando. A selezione costante sono
  5,7 FPS, coerenti con 173 ms per fotogramma.
- I muri: colonna di destra da 10,4 (1/12) a 1,5 ms (P-4); restano la
  pianta ricostruita (15,8 ms) e la colonna di sinistra (3,9 ms).
- In ogni prova quasi tutti i fotogrammi senza input hanno cambiato il
  modello (135 su 138, 188 su 190, 86 su 89, 80 su 80, 9 su 9, 4 su 5):
  è il ciclo continuo col mouse fermo (P-3).
- L'eseguibile delle prove (commit `72133f9`) è il commit di unione della
  PR di `c31149e` col ramo base: stesso albero di file, `git diff` vuoto.

## Cosa resta, misurato

- **Pianta ricostruita a ogni fotogramma** (B-6, P-7): nel progetto grande
  8,5 s per fotogramma anche con 1 muro; nella casa di esempio circa
  15 ms con i muri. È la causa principale che resta per il BIM.
- **Menu, barre e colonna di sinistra** (sotto): 2–5 ms nei rapporti
  dell'utente, fino a 28 ms con 10.000 elementi selezionati.

## Analisi: menu, barre e colonna di sinistra (senza modifiche)

**Correzione:** nel documento dei risultati di P-1 avevo sommato "menu e
barre" (`web_panels`) e "colonna di sinistra" (`left_state`) come se
fossero separati: il secondo è **dentro** il primo. Nei rapporti
dell'utente il totale è 2,8 ms con le linee e 5,1 ms con i muri, di cui
2,0 e 4,4 ms la colonna di sinistra.

Prova isolata (solo in una copia, [prove/prova-pannelli-solo-copia-isolata.rs](prove/prova-pannelli-solo-copia-isolata.rs),
risultati in [misure-grezze/9-pannelli-web-e-colonna-sinistra.txt](misure-grezze/9-pannelli-web-e-colonna-sinistra.txt)):

| Progetto | Colonna sinistra ricostruita | Dalla cache | Testo JSON inviato | Scriverlo e confrontarlo | Barra in alto |
|---|---|---|---|---|---|
| Casa (640 elementi) | 4,0 ms | 0,6 ms | 122 kB | 0,3 ms | 0,15 ms |
| Casa + 640 linee selezionate | 7,3 ms | 1,5 ms | 216 kB | 0,7 ms | 0,2 ms |
| Casa + 10.000 linee selezionate | 28,1 ms | 2,8 ms | 216 kB | 0,5 ms | 1,0 ms |

Cause, dal codice (`shell.rs`):
1. **La colonna di sinistra si ricostruisce a ogni fotogramma di Sposta.**
   `left_state` ha una cache, ma la chiave contiene la revisione del
   modello, che cambia a ogni fotogramma della modifica provvisoria; la
   cache resta ferma solo trascinando una maniglia (`dragging()`), non
   durante Sposta, Ruota, Duplica.
2. **Anche dalla cache costa:** a ogni fotogramma si copia l'intero albero
   (fino a 216 kB di JSON) e la chiave si costruisce scrivendo in testo
   tutta la selezione (0,5 ms con 10.000 selezionati).
3. **Ogni pannello web, a ogni fotogramma,** converte il suo stato in
   testo e lo confronta con quello inviato prima (`WebUi::send`), anche
   quando non è cambiato nulla.
4. **La barra di stato cambia a ogni fotogramma di trascinamento** (la
   misura in corso): viene rimandata al pannello web ogni volta. Il costo
   dalla parte del pannello web (WebView2, un processo a parte) non si
   misura dal programma.

Ottimizzazioni proposte (nessuna realizzata):

| # | Intervento | Beneficio atteso | Rischio |
|---|---|---|---|
| W-1 | La colonna di sinistra ferma durante ogni trascinamento (Sposta, Ruota, Duplica, come già per le maniglie), aggiornata alla fine | 2–28 ms per fotogramma di trascinamento | basso: durante Duplica le copie comparirebbero nell'albero solo a fine comando |
| W-2 | Ogni pannello tiene il testo già pronto e un numero di versione: niente copia dell'albero né confronto del testo quando nulla è cambiato | 0,3–3 ms per fotogramma, anche da fermi | basso |
| W-3 | Chiave della cache con un'impronta della selezione invece del testo | fino a 0,5 ms | basso |
| W-4 | Barra in alto: controllare cosa cresce con la selezione (1 ms con 10.000) | ~1 ms | basso |
| W-5 | Misurare sul PC dell'utente il costo del pannello web quando la barra di stato cambia a ogni fotogramma (Gestione attività, processi `msedgewebview2`) | da misurare | nessuno |

## Tabelle complete

### P-2 (9f787d0 → c41b662)

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Scena 3D costruita dal modello (CPU) | no | 10640 | 0 | 34.89 | 34.70 | ×1.0 | 0.00 → 0.00 | 0.00 → 0.00 |
| Ruota 1 muro | sì | 640 | 1 | 25.15 | 22.56 | ×1.1 | 0.00 → 0.00 | 2.67 → 2.39 |
| Scala 1 muro | sì | 640 | 1 | 22.63 | 21.18 | ×1.1 | 0.00 → 0.00 | 2.47 → 2.31 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 25.88 | 23.93 | ×1.1 | 0.00 → 0.00 | 2.72 → 2.48 |
| Diagnostica spenta: Sposta 1 muro | sì | 640 | 1 | 22.48 | 21.66 | ×1.0 | 0.00 → 0.00 | 2.46 → 2.33 |
| Diagnostica attiva: Sposta 1 muro | sì | 640 | 1 | 22.43 | 21.68 | ×1.0 | 0.00 → 0.00 | 2.44 → 2.34 |
| Diagnostica spenta: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 202.46 | 152.04 | ×1.3 | 0.00 → 0.00 | 1.28 → 1.13 |
| Diagnostica attiva: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 206.40 | 151.19 | ×1.4 | 0.00 → 0.00 | 1.25 → 1.10 |
| Disegna un muro (elastico) | sì | 640 | 0 | 1.09 | 1.17 | ×0.9 | 0.00 → 0.00 | 0.20 → 0.21 |
| Disegna una polilinea (elastico) | sì | 640 | 0 | 1.52 | 1.55 | ×1.0 | 0.00 → 0.00 | 0.21 → 0.22 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 24.34 | 22.07 | ×1.1 | 0.00 → 0.00 | 2.63 → 2.34 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 1.63 | 1.23 | ×1.3 | 0.00 → 0.00 | 0.14 → 0.11 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 149.72 | 149.51 | ×1.0 | 0.11 → 0.10 | 1.07 → 0.96 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 1.29 | 1.31 | ×1.0 | 0.00 → 0.00 | 0.12 → 0.12 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 140.56 | 145.81 | ×1.0 | 0.10 → 0.10 | 0.99 → 0.98 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 1.98 | 1.83 | ×1.1 | 0.00 → 0.00 | 0.14 → 0.14 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 141.41 | 147.93 | ×1.0 | 0.12 → 0.11 | 1.04 → 1.02 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 2.46 | 2.16 | ×1.1 | 0.01 → 0.01 | 0.15 → 0.15 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 149.03 | 150.71 | ×1.0 | 0.12 → 0.11 | 1.07 → 1.05 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 6.18 | 5.01 | ×1.2 | 0.01 → 0.01 | 0.23 → 0.24 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 163.75 | 152.28 | ×1.1 | 0.13 → 0.12 | 1.10 → 1.07 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 10.15 | 7.52 | ×1.3 | 0.02 → 0.02 | 0.31 → 0.30 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 177.67 | 154.14 | ×1.2 | 0.14 → 0.13 | 1.17 → 1.15 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 90.82 | 51.35 | ×1.8 | 0.11 → 0.10 | 1.05 → 1.05 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 307.87 | 161.47 | ×1.9 | 0.24 → 0.18 | 1.75 → 1.62 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 294.40 | 142.96 | ×2.1 | 0.28 → 0.23 | 2.28 → 2.30 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 389.71 | 182.53 | ×2.1 | 0.30 → 0.25 | 2.37 → 2.48 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 1.18 | 1.30 | ×0.9 | 0.00 → 0.00 | 0.11 → 0.12 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 4.45 | 4.02 | ×1.1 | 0.01 → 0.01 | 0.19 → 0.20 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 30.27 | 31.73 | ×1.0 | 0.04 → 0.04 | 0.27 → 0.30 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 32.05 | 31.45 | ×1.0 | 0.04 → 0.04 | 0.30 → 0.32 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 47.80 | 33.77 | ×1.4 | 0.06 → 0.05 | 0.44 → 0.43 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 1.22 | 1.32 | ×0.9 | 0.00 → 0.00 | 0.11 → 0.11 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 139.83 | 155.27 | ×0.9 | 0.10 → 0.10 | 0.99 → 1.06 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 1.28 | 1.44 | ×0.9 | 0.00 → 0.00 | 0.11 → 0.12 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 137.56 | 152.00 | ×0.9 | 0.10 → 0.10 | 0.99 → 1.04 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 1.99 | 1.98 | ×1.0 | 0.00 → 0.00 | 0.14 → 0.15 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 142.69 | 153.16 | ×0.9 | 0.12 → 0.12 | 1.02 → 1.04 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 2.61 | 2.15 | ×1.2 | 0.00 → 0.01 | 0.16 → 0.14 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 146.15 | 153.17 | ×1.0 | 0.12 → 0.11 | 1.03 → 1.07 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 7.05 | 5.35 | ×1.3 | 0.01 → 0.01 | 0.24 → 0.24 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 176.91 | 156.46 | ×1.1 | 0.13 → 0.12 | 1.13 → 1.13 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 11.16 | 7.38 | ×1.5 | 0.02 → 0.01 | 0.28 → 0.30 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 199.61 | 158.00 | ×1.3 | 0.14 → 0.13 | 1.23 → 1.20 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 118.75 | 53.59 | ×2.2 | 0.12 → 0.10 | 1.07 → 1.09 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 447.45 | 167.24 | ×2.7 | 0.26 → 0.18 | 1.73 → 1.74 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 408.86 | 144.52 | ×2.8 | 0.31 → 0.24 | 2.40 → 2.33 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 599.38 | 183.65 | ×3.3 | 0.36 → 0.25 | 2.60 → 2.42 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 1.28 | 1.15 | ×1.1 | 0.00 → 0.00 | 0.11 → 0.11 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 4.69 | 3.86 | ×1.2 | 0.01 → 0.01 | 0.18 → 0.19 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 31.91 | 31.27 | ×1.0 | 0.04 → 0.04 | 0.30 → 0.28 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 38.28 | 32.49 | ×1.2 | 0.05 → 0.04 | 0.37 → 0.32 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 63.98 | 34.02 | ×1.9 | 0.06 → 0.05 | 0.48 → 0.42 |
| Sposta 1 muro | no | 640 | 1 | 20.78 | 20.78 | ×1.0 | 0.01 → 0.01 | 2.33 → 2.31 |
| Sposta i muri del piano terra | no | 640 | 13 | 35.40 | 33.80 | ×1.0 | 0.01 → 0.01 | 14.48 → 13.91 |
| Sposta 1 muro | sì | 640 | 1 | 22.73 | 21.86 | ×1.0 | 0.01 → 0.01 | 2.49 → 2.42 |
| Sposta i muri del piano terra | sì | 640 | 13 | 37.49 | 33.61 | ×1.1 | 0.01 → 0.01 | 14.77 → 13.69 |
| Muri semplici: 1 muro | no | 18 | 1 | 1.96 | 2.09 | ×0.9 | 0.00 → 0.00 | 0.22 → 0.23 |
| Muri semplici: tutti | no | 18 | 14 | 1.79 | 1.82 | ×1.0 | 0.00 → 0.00 | 0.23 → 0.23 |
| Muri multistrato: 1 muro | no | 109 | 1 | 3.60 | 3.39 | ×1.1 | 0.00 → 0.00 | 0.29 → 0.26 |
| Muri multistrato: tutti | no | 109 | 5 | 3.21 | 3.16 | ×1.0 | 0.00 → 0.00 | 0.29 → 0.28 |
| Muri con porte e finestre | no | 640 | 35 | 35.44 | 35.20 | ×1.0 | 0.01 → 0.01 | 14.93 → 15.17 |
| Muro con giunzione (il vicino segue) | no | 640 | 1 | 22.81 | 22.36 | ×1.0 | 0.01 → 0.01 | 2.62 → 2.50 |
| Solai e coperture | no | 640 | 8 | 20.14 | 20.40 | ×1.0 | 0.01 → 0.01 | 0.40 → 0.37 |
| Gruppo misto BIM | no | 640 | 130 | 36.45 | 35.64 | ×1.0 | 0.01 → 0.01 | 14.85 → 15.05 |
| Ruota il gruppo misto BIM | no | 640 | 130 | 41.16 | 41.61 | ×1.0 | 0.02 → 0.02 | 16.02 → 16.18 |
| Progetto grande (24 copie): 1 muro | no | 3760 | 1 | 8687.13 | 8521.38 | ×1.0 | 0.38 → 0.36 | 39.87 → 39.44 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | no | 3760 | 3250 | 15412.74 | 15278.28 | ×1.0 | 0.83 → 0.47 | 6574.39 → 6744.29 |
| Muri semplici: 1 muro | sì | 18 | 1 | 2.40 | 2.23 | ×1.1 | 0.00 → 0.00 | 0.28 → 0.26 |
| Muri semplici: tutti | sì | 18 | 14 | 2.83 | 2.10 | ×1.4 | 0.00 → 0.00 | 0.35 → 0.27 |
| Muri multistrato: 1 muro | sì | 109 | 1 | 3.83 | 3.65 | ×1.0 | 0.00 → 0.00 | 0.30 → 0.28 |
| Muri multistrato: tutti | sì | 109 | 5 | 3.55 | 3.47 | ×1.0 | 0.00 → 0.00 | 0.32 → 0.30 |
| Muri con porte e finestre | sì | 640 | 35 | 39.80 | 33.79 | ×1.2 | 0.02 → 0.01 | 16.18 → 14.33 |
| Muro con giunzione (il vicino segue) | sì | 640 | 1 | 25.02 | 22.11 | ×1.1 | 0.01 → 0.01 | 2.75 → 2.46 |
| Solai e coperture | sì | 640 | 8 | 22.13 | 20.29 | ×1.1 | 0.01 → 0.01 | 0.43 → 0.35 |
| Gruppo misto BIM | sì | 640 | 130 | 39.11 | 35.04 | ×1.1 | 0.02 → 0.01 | 15.84 → 14.67 |
| Ruota il gruppo misto BIM | sì | 640 | 130 | 41.87 | 40.20 | ×1.0 | 0.02 → 0.01 | 16.08 → 15.93 |
| Progetto grande (24 copie): 1 muro | sì | 3760 | 1 | 8806.25 | 8990.58 | ×1.0 | 0.37 → 0.39 | 40.23 → 41.76 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | sì | 3760 | 3250 | 17967.20 | 14952.93 | ×1.2 | 0.76 → 0.42 | 7807.83 → 6547.66 |
| Pan (tasto centrale) | sì | 10640 | 0 | 2.16 | 2.08 | ×1.0 | 0.00 → 0.00 | 0.26 → 0.26 |
| Zoom (rotellina) | sì | 10640 | 0 | 1.89 | 1.70 | ×1.1 | 0.00 → 0.00 | 0.28 → 0.26 |
| Selezione a finestra | sì | 10640 | 438 | 3.56 | 3.67 | ×1.0 | 0.00 → 0.00 | 0.27 → 0.27 |

### P-4 (c41b662 → dbb88f0)

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Scena 3D costruita dal modello (CPU) | no | 10640 | 0 | 34.70 | 37.27 | ×0.9 | 0.00 → 0.00 | 0.00 → 0.00 |
| Ruota 1 muro | sì | 640 | 1 | 22.56 | 22.86 | ×1.0 | 0.00 → 0.00 | 2.39 → 2.45 |
| Scala 1 muro | sì | 640 | 1 | 21.18 | 21.75 | ×1.0 | 0.00 → 0.00 | 2.31 → 2.39 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 23.93 | 25.76 | ×0.9 | 0.00 → 0.00 | 2.48 → 2.70 |
| Diagnostica spenta: Sposta 1 muro | sì | 640 | 1 | 21.66 | 21.30 | ×1.0 | 0.00 → 0.00 | 2.33 → 2.32 |
| Diagnostica attiva: Sposta 1 muro | sì | 640 | 1 | 21.68 | 22.25 | ×1.0 | 0.00 → 0.00 | 2.34 → 2.47 |
| Diagnostica spenta: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 152.04 | 142.79 | ×1.1 | 0.00 → 0.00 | 1.13 → 1.15 |
| Diagnostica attiva: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 151.19 | 145.75 | ×1.0 | 0.00 → 0.00 | 1.10 → 1.14 |
| Disegna un muro (elastico) | sì | 640 | 0 | 1.17 | 1.25 | ×0.9 | 0.00 → 0.00 | 0.21 → 0.24 |
| Disegna una polilinea (elastico) | sì | 640 | 0 | 1.55 | 1.55 | ×1.0 | 0.00 → 0.00 | 0.22 → 0.22 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 22.07 | 22.27 | ×1.0 | 0.00 → 0.00 | 2.34 → 2.39 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 1.23 | 1.67 | ×0.7 | 0.00 → 0.00 | 0.11 → 0.14 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 149.51 | 144.00 | ×1.0 | 0.10 → 0.11 | 0.96 → 0.99 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 1.31 | 1.39 | ×0.9 | 0.00 → 0.00 | 0.12 → 0.13 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 145.81 | 142.27 | ×1.0 | 0.10 → 0.11 | 0.98 → 1.00 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 1.83 | 1.78 | ×1.0 | 0.00 → 0.00 | 0.14 → 0.14 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 147.93 | 142.50 | ×1.0 | 0.11 → 0.12 | 1.02 → 1.02 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 2.16 | 2.38 | ×0.9 | 0.01 → 0.01 | 0.15 → 0.17 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 150.71 | 141.37 | ×1.1 | 0.11 → 0.12 | 1.05 → 1.03 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 5.01 | 5.12 | ×1.0 | 0.01 → 0.01 | 0.24 → 0.26 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 152.28 | 141.18 | ×1.1 | 0.12 → 0.12 | 1.07 → 1.04 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 7.52 | 7.60 | ×1.0 | 0.02 → 0.02 | 0.30 → 0.32 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 154.14 | 145.27 | ×1.1 | 0.13 → 0.12 | 1.15 → 1.15 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 51.35 | 52.97 | ×1.0 | 0.10 → 0.11 | 1.05 → 1.27 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 161.47 | 157.21 | ×1.0 | 0.18 → 0.20 | 1.62 → 1.82 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 142.96 | 132.63 | ×1.1 | 0.23 → 0.22 | 2.30 → 2.48 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 182.53 | 168.91 | ×1.1 | 0.25 → 0.24 | 2.48 → 2.60 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 1.30 | 1.24 | ×1.0 | 0.00 → 0.00 | 0.12 → 0.12 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 4.02 | 3.80 | ×1.1 | 0.01 → 0.01 | 0.20 → 0.21 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 31.73 | 30.59 | ×1.0 | 0.04 → 0.04 | 0.30 → 0.28 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 31.45 | 31.38 | ×1.0 | 0.04 → 0.05 | 0.32 → 0.33 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 33.77 | 34.91 | ×1.0 | 0.05 → 0.06 | 0.43 → 0.48 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 1.32 | 1.29 | ×1.0 | 0.00 → 0.00 | 0.11 → 0.11 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 155.27 | 144.86 | ×1.1 | 0.10 → 0.11 | 1.06 → 1.01 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 1.44 | 1.38 | ×1.0 | 0.00 → 0.00 | 0.12 → 0.12 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 152.00 | 136.54 | ×1.1 | 0.10 → 0.11 | 1.04 → 0.98 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 1.98 | 1.90 | ×1.0 | 0.00 → 0.01 | 0.15 → 0.14 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 153.16 | 140.84 | ×1.1 | 0.12 → 0.12 | 1.04 → 1.04 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 2.15 | 2.11 | ×1.0 | 0.01 → 0.01 | 0.14 → 0.15 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 153.17 | 141.02 | ×1.1 | 0.11 → 0.12 | 1.07 → 1.02 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 5.35 | 5.03 | ×1.1 | 0.01 → 0.01 | 0.24 → 0.25 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 156.46 | 141.00 | ×1.1 | 0.12 → 0.12 | 1.13 → 1.05 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 7.38 | 7.58 | ×1.0 | 0.01 → 0.02 | 0.30 → 0.32 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 158.00 | 139.16 | ×1.1 | 0.13 → 0.12 | 1.20 → 1.09 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 53.59 | 47.38 | ×1.1 | 0.10 → 0.09 | 1.09 → 1.12 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 167.24 | 148.42 | ×1.1 | 0.18 → 0.18 | 1.74 → 1.72 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 144.52 | 134.25 | ×1.1 | 0.24 → 0.22 | 2.33 → 2.51 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 183.65 | 166.84 | ×1.1 | 0.25 → 0.24 | 2.42 → 2.54 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 1.15 | 1.15 | ×1.0 | 0.00 → 0.00 | 0.11 → 0.11 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 3.86 | 3.73 | ×1.0 | 0.01 → 0.01 | 0.19 → 0.19 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 31.27 | 29.64 | ×1.1 | 0.04 → 0.04 | 0.28 → 0.26 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 32.49 | 30.92 | ×1.1 | 0.04 → 0.04 | 0.32 → 0.29 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 34.02 | 32.41 | ×1.0 | 0.05 → 0.05 | 0.42 → 0.41 |
| Sposta 1 muro | no | 640 | 1 | 20.78 | 20.48 | ×1.0 | 0.01 → 0.01 | 2.31 → 2.29 |
| Sposta i muri del piano terra | no | 640 | 13 | 33.80 | 20.12 | ×1.7 | 0.01 → 0.01 | 13.91 → 2.35 |
| Sposta 1 muro | sì | 640 | 1 | 21.86 | 20.57 | ×1.1 | 0.01 → 0.01 | 2.42 → 2.27 |
| Sposta i muri del piano terra | sì | 640 | 13 | 33.61 | 21.41 | ×1.6 | 0.01 → 0.01 | 13.69 → 2.44 |
| Muri semplici: 1 muro | no | 18 | 1 | 2.09 | 1.99 | ×1.1 | 0.00 → 0.00 | 0.23 → 0.22 |
| Muri semplici: tutti | no | 18 | 14 | 1.82 | 1.79 | ×1.0 | 0.00 → 0.00 | 0.23 → 0.23 |
| Muri multistrato: 1 muro | no | 109 | 1 | 3.39 | 3.62 | ×0.9 | 0.00 → 0.00 | 0.26 → 0.28 |
| Muri multistrato: tutti | no | 109 | 5 | 3.16 | 3.22 | ×1.0 | 0.00 → 0.00 | 0.28 → 0.30 |
| Muri con porte e finestre | no | 640 | 35 | 35.20 | 20.55 | ×1.7 | 0.01 → 0.01 | 15.17 → 2.39 |
| Muro con giunzione (il vicino segue) | no | 640 | 1 | 22.36 | 21.96 | ×1.0 | 0.01 → 0.01 | 2.50 → 2.55 |
| Solai e coperture | no | 640 | 8 | 20.40 | 18.96 | ×1.1 | 0.01 → 0.01 | 0.37 → 0.34 |
| Gruppo misto BIM | no | 640 | 130 | 35.64 | 22.09 | ×1.6 | 0.01 → 0.01 | 15.05 → 2.52 |
| Ruota il gruppo misto BIM | no | 640 | 130 | 41.61 | 23.92 | ×1.7 | 0.02 → 0.01 | 16.18 → 2.49 |
| Progetto grande (24 copie): 1 muro | no | 3760 | 1 | 8521.38 | 8632.78 | ×1.0 | 0.36 → 0.34 | 39.44 → 40.29 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | no | 3760 | 3250 | 15278.28 | 8497.25 | ×1.8 | 0.47 → 0.44 | 6744.29 → 42.30 |
| Muri semplici: 1 muro | sì | 18 | 1 | 2.23 | 2.32 | ×1.0 | 0.00 → 0.00 | 0.26 → 0.27 |
| Muri semplici: tutti | sì | 18 | 14 | 2.10 | 2.07 | ×1.0 | 0.00 → 0.00 | 0.27 → 0.28 |
| Muri multistrato: 1 muro | sì | 109 | 1 | 3.65 | 3.73 | ×1.0 | 0.00 → 0.00 | 0.28 → 0.30 |
| Muri multistrato: tutti | sì | 109 | 5 | 3.47 | 3.39 | ×1.0 | 0.00 → 0.00 | 0.30 → 0.30 |
| Muri con porte e finestre | sì | 640 | 35 | 33.79 | 21.79 | ×1.6 | 0.01 → 0.01 | 14.33 → 2.47 |
| Muro con giunzione (il vicino segue) | sì | 640 | 1 | 22.11 | 21.94 | ×1.0 | 0.01 → 0.01 | 2.46 → 2.48 |
| Solai e coperture | sì | 640 | 8 | 20.29 | 19.76 | ×1.0 | 0.01 → 0.01 | 0.35 → 0.35 |
| Gruppo misto BIM | sì | 640 | 130 | 35.04 | 23.07 | ×1.5 | 0.01 → 0.01 | 14.67 → 2.61 |
| Ruota il gruppo misto BIM | sì | 640 | 130 | 40.20 | 25.11 | ×1.6 | 0.01 → 0.01 | 15.93 → 2.54 |
| Progetto grande (24 copie): 1 muro | sì | 3760 | 1 | 8990.58 | 8830.12 | ×1.0 | 0.39 → 0.37 | 41.76 → 41.08 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | sì | 3760 | 3250 | 14952.93 | 8658.82 | ×1.7 | 0.42 → 0.50 | 6547.66 → 42.80 |
| Pan (tasto centrale) | sì | 10640 | 0 | 2.08 | 1.97 | ×1.1 | 0.00 → 0.00 | 0.26 → 0.26 |
| Zoom (rotellina) | sì | 10640 | 0 | 1.70 | 1.64 | ×1.0 | 0.00 → 0.00 | 0.26 → 0.26 |
| Selezione a finestra | sì | 10640 | 438 | 3.67 | 3.43 | ×1.1 | 0.00 → 0.00 | 0.27 → 0.26 |
