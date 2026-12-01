# Risultati di P-0 e P-1 (1/12/2026)

- **P-0** diagnostica per fasi: `873709c`. Banchi BIM con verifica di
  correttezza: `d93293b`.
- **P-1** indice dei riferimenti inversi ed esclusione degli snap tenuta
  per comando: `7afdd6a`.
- Misure: macchina di sviluppo (macchina virtuale a 4 thread, senza GPU),
  build `fast`, schermo simulato 3840×2160 con scala 1,5, stessi banchi e
  stesse condizioni prima (`d93293b`) e dopo (`7afdd6a`). Tempi solo CPU,
  in ms per fotogramma, mediana.
- CSV: [misure/20261201-prima-p1-d93293b-macchina-sviluppo-4k.csv](misure/20261201-prima-p1-d93293b-macchina-sviluppo-4k.csv)
  e [misure/20261201-dopo-p1-7afdd6a-macchina-sviluppo-4k.csv](misure/20261201-dopo-p1-7afdd6a-macchina-sviluppo-4k.csv).
- Confronto rifatto con `python3 prove/confronta-banchi.py prima.csv dopo.csv`.

## In sintesi

| Caso | Prima | Dopo | |
|---|---|---|---|
| 640 linee, progetto vuoto (come le prove dell'utente), OSNAP spento | 15,2 ms | 4,9 ms | ×3,1 |
| 640 linee, progetto vuoto, OSNAP acceso | 17,0 ms | 5,7 ms | ×3,0 |
| 1.000 linee su 10.640 elementi | 564 ms | 178 ms | ×3,2 |
| 10.000 linee su 10.640 elementi | 4.220 ms | 394 ms | ×10,7 |
| 1.000 polilinee | 94 ms | 50 ms | ×1,9 |
| Muri del piano terra (13) | 37,5 ms | 33,9 ms | ×1,1 |
| Gruppo misto BIM (130 elementi) | 40,7 ms | 39,8 ms | ×1,0 |
| Progetto grande, 1 muro | 10.146 ms | 9.095 ms | ×1,1 |

Esclusione degli snap: con 10.000 selezionati da 2.081 a 0,5 ms; colonna
di destra (suggerimento di Elimina) da 1.783 a 3,9 ms.

**Dove P-1 non basta (nuove cause, misurate, non ancora trattate):**
- **Progetto grande BIM** (casa più 24 copie del piano terra: 3.760
  elementi, 361 muri): la **pianta ricostruita** costa circa 9 s per
  fotogramma (8.920–9.460 ms), anche spostando un solo muro. È la causa
  B-6 (pianta ricostruita per intero) su un progetto BIM vero: qui domina
  tutto il resto.
- **Colonna di destra con molti muri selezionati:** 7,7–8,1 s con 3.250
  elementi del progetto grande; 13–16 ms con i 13 muri della casa. È
  "Aggancia in alto" ricalcolato a ogni fotogramma per ogni muro (B-2, da
  P-4).
- Nei casi BIM della casa di esempio i tempi restano 20–45 ms: li fanno la
  pianta ricostruita (B-6) e la colonna di destra (B-2), non l'esclusione
  degli snap.

## Indice: memoria e costi (banco `bench_reference_index`)

| Progetto | Elementi | Costruzione da zero | Memoria | Dipendenti di tutti i muri: indice / ricerca | Una porta dentro e fuori |
|---|---|---|---|---|---|
| Casa di esempio | 640 | 0,06 ms | ~27 kB | 0,001 / 0,2 ms | 0,002 ms |
| Casa + 10.000 linee | 10.640 | 0,58 ms | ~314 kB | 0,001 / 4,2 ms | 0,010 ms |
| Progetto grande | 3.760 | 0,49 ms | ~172 kB | 0,020 / 32,3 ms | 0,007 ms |

L'indice non si ricostruisce mai durante uno spostamento: una sostituzione
che non cambia i riferimenti (ogni fotogramma di Sposta) non lo tocca, e
la copia del modello lo condivide.

## Regressioni

Nessuna regressione funzionale: tutti i banchi verificano Esc, Annulla e
Ripeti, e i 1.095 test passano con la verifica dell'indice attiva. Nei
tempi, alcuni casi piccoli variano di qualche decimo di ms in più o in meno
(per esempio 160 linee in progetto vuoto senza OSNAP: 1,63 → 2,03 ms;
multistrato 1 muro con OSNAP: 3,74 → 4,24 ms): sotto il millisecondo è
rumore della macchina virtuale, e i casi simili con OSNAP acceso vanno
nell'altro verso.

## Tabella completa

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 1.54 | 1.23 | ×1.3 | 0.01 → 0.00 | 0.14 → 0.12 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 147.65 | 151.53 | ×1.0 | 0.85 → 0.14 | 1.97 → 1.58 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 1.45 | 1.39 | ×1.0 | 0.01 → 0.00 | 0.16 → 0.15 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 154.37 | 147.51 | ×1.0 | 2.99 → 0.14 | 3.55 → 1.62 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 2.15 | 2.06 | ×1.0 | 0.19 → 0.01 | 0.34 → 0.17 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 196.37 | 149.93 | ×1.3 | 20.14 → 0.17 | 20.63 → 1.62 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 3.12 | 3.22 | ×1.0 | 0.44 → 0.01 | 0.61 → 0.21 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 224.44 | 155.58 | ×1.4 | 31.05 → 0.18 | 32.59 → 1.66 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 19.59 | 7.04 | ×2.8 | 5.81 → 0.02 | 6.15 → 0.34 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 411.53 | 175.47 | ×2.3 | 119.75 → 0.21 | 120.94 → 1.89 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 39.22 | 10.08 | ×3.9 | 13.62 → 0.02 | 14.14 → 0.39 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 563.91 | 177.95 | ×3.2 | 177.67 → 0.23 | 186.01 → 1.85 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 728.81 | 90.09 | ×8.1 | 319.65 → 0.18 | 316.84 → 1.51 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 2343.12 | 307.95 | ×7.6 | 975.70 → 0.40 | 1057.60 → 2.63 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 3896.66 | 283.01 | ×13.8 | 1713.00 → 0.43 | 1743.87 → 3.76 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 4219.51 | 393.82 | ×10.7 | 2081.41 → 0.52 | 1782.99 → 3.94 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 1.63 | 2.03 | ×0.8 | 0.24 → 0.00 | 0.38 → 0.21 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 15.15 | 4.86 | ×3.1 | 4.50 → 0.01 | 4.90 → 0.25 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 34.02 | 35.35 | ×1.0 | 0.14 → 0.05 | 0.46 → 0.45 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 39.19 | 41.34 | ×0.9 | 2.12 → 0.08 | 2.41 → 0.53 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 94.26 | 49.94 | ×1.9 | 20.72 → 0.09 | 21.15 → 0.61 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 1.34 | 1.19 | ×1.1 | 0.01 → 0.00 | 0.13 → 0.12 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 151.37 | 159.24 | ×1.0 | 0.88 → 0.15 | 2.04 → 1.74 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 1.74 | 1.27 | ×1.4 | 0.02 → 0.00 | 0.20 → 0.13 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 161.67 | 170.76 | ×0.9 | 3.05 → 0.15 | 3.80 → 1.76 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 4.87 | 2.29 | ×2.1 | 0.42 → 0.01 | 0.73 → 0.17 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 210.20 | 154.70 | ×1.4 | 19.93 → 0.17 | 21.44 → 1.67 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 3.86 | 2.94 | ×1.3 | 0.50 → 0.01 | 0.70 → 0.21 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 234.69 | 160.47 | ×1.5 | 31.33 → 0.17 | 31.59 → 1.78 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 17.84 | 6.94 | ×2.6 | 5.07 → 0.01 | 5.39 → 0.27 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 515.71 | 186.17 | ×2.8 | 137.34 → 0.20 | 158.13 → 1.89 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 47.13 | 12.43 | ×3.8 | 14.68 → 0.03 | 16.68 → 0.43 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 619.84 | 207.12 | ×3.0 | 186.92 → 0.22 | 230.15 → 2.03 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 823.74 | 118.41 | ×7.0 | 344.85 → 0.18 | 322.08 → 1.51 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 2599.21 | 407.81 | ×6.4 | 1109.57 → 0.36 | 982.62 → 2.36 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 4418.07 | 394.97 | ×11.2 | 1952.66 → 0.43 | 2060.68 → 3.62 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 4547.66 | 605.90 | ×7.5 | 2100.64 → 0.51 | 1920.14 → 4.00 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 2.12 | 1.51 | ×1.4 | 0.32 → 0.00 | 0.49 → 0.16 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 16.98 | 5.65 | ×3.0 | 5.17 → 0.01 | 5.66 → 0.29 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 34.05 | 33.85 | ×1.0 | 0.14 → 0.05 | 0.43 → 0.41 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 42.55 | 37.91 | ×1.1 | 2.16 → 0.06 | 2.50 → 0.46 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 105.04 | 63.22 | ×1.7 | 20.56 → 0.09 | 21.08 → 0.62 |
| Sposta 1 muro | no | 640 | 1 | 25.93 | 23.32 | ×1.1 | 0.05 → 0.02 | 2.79 → 2.61 |
| Sposta i muri del piano terra | no | 640 | 13 | 37.51 | 33.92 | ×1.1 | 0.17 → 0.02 | 14.62 → 13.37 |
| Sposta 1 muro | sì | 640 | 1 | 29.70 | 25.13 | ×1.2 | 0.06 → 0.02 | 3.37 → 2.68 |
| Sposta i muri del piano terra | sì | 640 | 13 | 47.00 | 37.70 | ×1.2 | 0.20 → 0.02 | 17.80 → 14.19 |
| Muri semplici: 1 muro | no | 18 | 1 | 3.28 | 2.13 | ×1.5 | 0.01 → 0.00 | 0.39 → 0.27 |
| Muri semplici: tutti | no | 18 | 14 | 2.02 | 1.90 | ×1.1 | 0.01 → 0.00 | 0.28 → 0.26 |
| Muri multistrato: 1 muro | no | 109 | 1 | 3.66 | 3.43 | ×1.1 | 0.01 → 0.00 | 0.32 → 0.30 |
| Muri multistrato: tutti | no | 109 | 5 | 3.19 | 3.72 | ×0.9 | 0.01 → 0.00 | 0.32 → 0.37 |
| Muri con porte e finestre | no | 640 | 35 | 37.67 | 36.07 | ×1.0 | 0.17 → 0.02 | 15.59 → 14.77 |
| Muro con giunzione (il vicino segue) | no | 640 | 1 | 23.92 | 23.41 | ×1.0 | 0.04 → 0.02 | 2.72 → 2.65 |
| Solai e coperture | no | 640 | 8 | 21.00 | 21.16 | ×1.0 | 0.10 → 0.02 | 0.57 → 0.54 |
| Gruppo misto BIM | no | 640 | 130 | 40.68 | 39.77 | ×1.0 | 0.97 → 0.02 | 16.45 → 15.50 |
| Ruota il gruppo misto BIM | no | 640 | 130 | 42.31 | 41.49 | ×1.0 | 0.95 → 0.02 | 16.27 → 15.40 |
| Progetto grande (24 copie): 1 muro | no | 3760 | 1 | 10146.21 | 9094.81 | ×1.1 | 0.75 → 0.58 | 48.25 → 49.35 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | no | 3760 | 3250 | 17226.90 | 17184.77 | ×1.0 | 178.88 → 1.15 | 7778.62 → 7693.50 |
| Muri semplici: 1 muro | sì | 18 | 1 | 2.23 | 2.30 | ×1.0 | 0.00 → 0.00 | 0.27 → 0.29 |
| Muri semplici: tutti | sì | 18 | 14 | 2.01 | 2.07 | ×1.0 | 0.01 → 0.00 | 0.27 → 0.28 |
| Muri multistrato: 1 muro | sì | 109 | 1 | 3.74 | 4.24 | ×0.9 | 0.01 → 0.00 | 0.33 → 0.38 |
| Muri multistrato: tutti | sì | 109 | 5 | 3.72 | 3.80 | ×1.0 | 0.01 → 0.00 | 0.39 → 0.39 |
| Muri con porte e finestre | sì | 640 | 35 | 38.82 | 39.22 | ×1.0 | 0.16 → 0.02 | 15.37 → 15.30 |
| Muro con giunzione (il vicino segue) | sì | 640 | 1 | 24.95 | 24.80 | ×1.0 | 0.05 → 0.02 | 2.75 → 2.73 |
| Solai e coperture | sì | 640 | 8 | 24.44 | 23.55 | ×1.0 | 0.11 → 0.02 | 0.66 → 0.59 |
| Gruppo misto BIM | sì | 640 | 130 | 42.04 | 40.06 | ×1.0 | 0.95 → 0.02 | 16.36 → 15.23 |
| Ruota il gruppo misto BIM | sì | 640 | 130 | 44.74 | 43.42 | ×1.0 | 0.97 → 0.02 | 16.84 → 15.65 |
| Progetto grande (24 copie): 1 muro | sì | 3760 | 1 | 9159.27 | 9144.05 | ×1.0 | 0.76 → 0.52 | 48.38 → 46.84 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | sì | 3760 | 3250 | 18414.54 | 17947.39 | ×1.0 | 186.01 → 1.18 | 8238.33 → 8099.94 |

## Collaudo dell'utente (1/12/2026, anteprima 71ca057 = b7d7322)

Rapporti in [rapporti-utente/](rapporti-utente/) (file `20261201-*-p1-*`).
Windows 11, i7-13620H, Intel UHD, 3840×2160 a 60 Hz, scala 1,5. Valori del
solo trascinamento di Sposta col mouse in movimento, ricavati con
`prove/analisi-rapporti/trascinamento_di_sposta.py` (vedi sotto il
difetto del riepilogo).

| Prova | Prima (30/11) | Dopo P-1 (1/12) |
|---|---|---|
| 640 linee, OSNAP spento: latenza interna mediana | 46,6 ms | **21,7 ms** (p95 24,9) |
| 640 linee, OSNAP spento: FPS reali | 20,6 | **43,7** |
| 640 linee, OSNAP acceso: latenza interna mediana | 60,3 ms | **34,8 ms** (p95 40,8) |
| 640 linee, OSNAP acceso: FPS reali | 16,1 | **27,4** |
| Muri con porte e finestre (188 elementi), OSNAP spento / acceso | — | 34,8 / 35,5 ms, 28 FPS |

Dove va il tempo, per fotogramma (mediane):

| Sezione | 640 linee spento | 640 linee acceso | Muri spento | Muri acceso |
|---|---|---|---|---|
| Esclusione degli snap (prima: 13,2 / 12,8 ms) | 0,05 | 0,05 | 0,01 | 0,01 |
| Colonna di destra (prima: 14,0 / 14,2 ms) | 0,4 | 0,4 | **10,4** | **10,2** |
| Ricerca degli snap | 1,0 | **7,3** | 0,2 | 0,5 |
| Vista 2D (con la ricerca) | 10,0 | **23,2** | 2,3 | 3,3 |
| Pianta ricostruita | 5,3 | 5,2 | **15,2** | **15,2** |
| Menu e barre (pannelli web) | 2,8 | 3,0 | 5,1 | 4,9 |
| Colonna di sinistra | 2,0 | 2,1 | 4,4 | 4,2 |
| Fotogramma (interfaccia) | 19,4 | 32,6 | 33,6 | 34,1 |

Le cause che restano sono quelle già misurate e non ancora autorizzate:
con le linee e OSNAP acceso, le ricerche in liste (B-3, P-2: ricerca
degli snap e disegno con la selezione); con i muri, la pianta
ricostruita (B-6, P-7) e "Aggancia in alto" nella colonna di destra
(B-2, P-4). Menu, barre e colonna di sinistra non erano ancora stati
analizzati. **Corretto il 2/12/2026:** la colonna di sinistra è dentro
"menu e barre", non va sommata: il totale è 2,8 ms (linee) e 5,1 ms
(muri). Vedi [d1-p2-p4-risultati.md](d1-p2-p4-risultati.md).

**Difetto della diagnostica (formato 2):** lo stato "Sposta scelto da un
pulsante, in attesa che il puntatore entri in una vista" (`armed`) è
contato come trascinamento: nelle due prove 110 e 142 fotogrammi, circa
2,5 s, con comando Select e 0 selezionati. Abbassa gli FPS del
trascinamento nel riepilogo (44,8 contro 43,7 reali; 32,1 contro 28,0).
Non cambia il resto. Da correggere: quello stato è "comando in attesa".
