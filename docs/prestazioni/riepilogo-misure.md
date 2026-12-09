# Riepilogo delle misure della roadmap di ottimizzazione (28/11 – 7/12/2026)

Raccoglie in un posto solo le misure già fatte e documentate, fase per
fase, dalla diagnostica iniziale alla correzione di CG-1. Non sono state
rifatte: ogni riga rimanda al documento con le tabelle complete e i dati
grezzi. L'unica misura nuova è il controllo finale del §4 (stessi banchi
permanenti, versione di riferimento 9ee032f).

**Due fonti, da non mescolare:**

| | Ambiente di sviluppo (qui) | PC dell'utente |
|---|---|---|
| Macchina | contenitore Linux, 4 processori virtuali, nessuna scheda grafica (3D su renderer software) | Windows 11, Intel i7-13620H, 32 GB, Intel UHD integrata |
| Schermo | simulato (di solito 3840 × 2160 al 150%, o 1600 × 1000) | BenQ 3840 × 2160 al 150% (30 → 60 Hz); dal 5/12 anche 2560 × 1600 a 165 Hz |
| Strumento | banchi permanenti (`bench_tests.rs`, `p7b*_tests.rs`, `p6_tests.rs`): eventi simulati, profilo `fast` o `release` | rapporti di diagnostica del programma (formati 1–6), archiviati in [rapporti-utente/](rapporti-utente/) |
| Che cosa misura | tempo CPU per fotogramma, per parti; mai la scheda grafica | tempo per fotogramma, latenza interna, fotogrammi al secondo reali; non la scheda grafica (Intel con Vulkan non dà i tempi), non la latenza fisica |
| Affidabilità | rumore ±15–30% tra un giro e l'altro: i confronti validi sono quelli **a turni nello stesso programma** | una registrazione per prova; confronti validi a parità di progetto e di selezione |

I valori assoluti delle due fonti **non si confrontano tra loro**: il PC
dell'utente è più veloce sulla CPU e ha una scheda grafica vera.

## 1. Ambiente di sviluppo: risultati per fase

Valori: mediana del tempo per fotogramma durante il comando, prima →
dopo, salvo dove scritto.

### Diagnostica e base (28/11, 6f6f94f) — [analisi.md](analisi.md)
Misura di riferimento iniziale dei banchi
([misure/20261128-base-6f6f94f-macchina-sviluppo.csv](misure/20261128-base-6f6f94f-macchina-sviluppo.csv)).

### P-1, indice dei riferimenti inversi (1/12) — [p0-p1-risultati.md](p0-p1-risultati.md)

| Caso | Prima | Dopo |
|---|---|---|
| 640 linee, progetto vuoto, OSNAP spento / acceso | 15,2 / 17,0 ms | 4,9 / 5,7 ms |
| 1.000 linee su 10.640 elementi | 564 ms | 178 ms |
| 10.000 linee su 10.640 elementi | 4.220 ms | 394 ms |
| 1.000 polilinee | 94 ms | 50 ms |
| Progetto grande BIM, 1 muro | 10,1 s | 9,1 s |

### P-2 (selezione e Snap) e P-4 (calcoli dell'interfaccia) (1–2/12) — [d1-p2-p4-risultati.md](d1-p2-p4-risultati.md)

| Caso | Prima | Dopo |
|---|---|---|
| 10.000 linee, OSNAP acceso: ricerca Snap / fotogramma | 149 ms / 599 ms | 1,4 ms / 184 ms |
| Progetto grande, tutto il piano, OSNAP acceso | 18,0 s | 15,0 s (P-2) → 8,5 s (P-4) |
| Muri con porte e finestre: colonna di destra / fotogramma | 15,2 / 35,2 ms | 2,4 / 20,6 ms |
| Progetto grande, tutto il piano: colonna di destra | 6.744 ms | 42 ms |

### P-3 (mouse fermo) e W-1…W-3 (colonna di sinistra, pannelli web) (3–4/12) — [p3-w-risultati.md](p3-w-risultati.md)

| Caso | Prima | Dopo |
|---|---|---|
| Mouse fermo durante Sposta: fotogrammi che cambiano il modello | 123 su 123 | 0 su 123 |
| Mouse fermo, 640 linee | 8,8 ms | 1,7 ms |
| Mouse fermo, casa + 10.000 linee | 246 ms | 14,8 ms |
| Sposta 1 muro (casa) | 32,2 ms | 26,8 ms |
| Ruota gruppo misto / maniglia di un muro | 35,4 / 29,0 ms | 5,4 / 4,8 ms |

Menu (correzione del 4/12, [menu-regressione-analisi.md](menu-regressione-analisi.md)):
misurati sul PC dell'utente (§2).

### P-7 fase A (pianta costruita da zero) (4/12) — [p7a-risultati.md](p7a-risultati.md)

| Pianta | Prima | Dopo A1 + A2 |
|---|---|---|
| BIM 8 copie | 762–784 ms | 370–411 ms |
| BIM 16 copie | 3.033–3.088 ms | 1.345 ms |
| casa + 10.000 linee | 107–109 ms | 80,5–83,0 ms |

### P-5 (OSNAP spento) (5/12) — [p5-risultati.md](p5-risultati.md)

Snap della vista 3D non più raccolti con OSNAP spento: 62–65 ms (casa)
e 367–415 ms (BIM 8) per fotogramma eliminati.

### P-7 fase B (5–7/12)

| Fase | Caso | Prima | Dopo | Documento |
|---|---|---|---|---|
| B-0 | base: BIM 8 / BIM 16, 1 muro | 475 / 1.507 ms | — | [p7-b0-risultati.md](p7-b0-risultati.md) |
| B-1 | neutra per velocità (beneficio d'integrità); copia dell'anteprima con 10.000 elementi | — | 2,25 ms | [p7-b1-risultati.md](p7-b1-risultati.md) |
| B-S | BIM 8, 1 muro, vista 3D accanto | 822–836 ms | 476–484 ms | [p7-bs-risultati.md](p7-bs-risultati.md) |
| B-S | Specchia / Offset 1 muro (casa), vista 3D | 84–95 ms | 24–28 ms | |
| B-2 | Sposta 1 linea su 10.000 | 122 ms | 49 ms | [p7-b2-risultati.md](p7-b2-risultati.md) |
| B-2 | BIM 24, 1 linea | 3.125 ms | 144 ms | |
| B-3 | BIM 8, Sposta 1 muro | 431 ms | 98–108 ms | [p7-b3-risultati.md](p7-b3-risultati.md) |
| B-3 | BIM 24, Sposta 1 muro | 3.061–3.105 ms | 215–244 ms | |
| B-3 | BIM 24, maniglia 1 muro | 2.902–2.937 ms | 229–260 ms | |
| B-4 | CPU del 3D, BIM 24 | 131,9 ms | 12,9 ms | [p7-b4-risultati.md](p7-b4-risultati.md) |
| B-4 | dati alla scheda grafica per aggiornamento, BIM 24 | 93,4 MB | 7,0 MB | |
| B-4 | 3D allineato a mouse fermo, BIM 24 | 476 ms | 304 ms | |
| B-5 | zoom rapido BIM 24 (mediana / p95) | 12,4 / 38,2 ms | 3,0 / 3,4 ms | [p7-b5-risultati.md](p7-b5-risultati.md) |
| B-5 | fine del movimento, BIM 24 | 44,1 ms | 22,3 ms | |
| B-5 | vertici preparati dalla CPU per fotogramma, BIM 24 | 435.000 | 16.000 | |
| B-5 | BIM 24, Sposta 1 muro | 290 ms | 212 ms | |

### P-6 (pianta e 3D allineati al cursore) (7/12) — [p6-risultati.md](p6-risultati.md)

| Caso | Prima | Dopo |
|---|---|---|
| Fotogrammi con la pianta un passo indietro (casa / BIM 8 / BIM 24) | 32 / 40 / 38 su 40 | 0 su 40 |
| 3D allineato a mouse fermo, BIM 8 | 595–1.019 ms | 187–460 ms |
| 3D allineato a mouse fermo, BIM 24 | 4,1–5,7 s | 374–437 ms |
| Tempo CPU per fotogramma | invariato | invariato |

### CG-1 (giunzioni in White Model e Maquette) (7/12) — [cg1-risultati.md](cg1-risultati.md)

Ricerca delle giunzioni sulla scena intera: casa 106 → 113–132 ms,
BIM 24 1.227 → 1.174–1.263 ms (invariata, nel rumore).

## 2. PC dell'utente: rapporti di diagnostica

Trascinamento di Sposta col mouse in movimento, mediane per fotogramma.
Ogni rapporto originale è in [rapporti-utente/](rapporti-utente/).

| Data, versione | Progetto, prova | Risultato | Documento |
|---|---|---|---|
| 30/11 (prima della roadmap) | 640 linee, OSNAP spento / acceso | latenza interna 46,6 / 60,3 ms; 20,6 / 16,1 FPS | [p0-p1-risultati.md](p0-p1-risultati.md) |
| 1/12, P-1 | 640 linee, spento / acceso | 21,7 / 34,8 ms; 43,7 / 27,4 FPS | idem |
| 1/12, P-1 | muri con porte e finestre (188), spento / acceso | 34,8 / 35,5 ms; 28 FPS | idem |
| 2/12, P-2 + P-4 | 640 linee, spento / acceso | 16,7 / 18,6 ms; 56,1 / 51,8 FPS | [d1-p2-p4-risultati.md](d1-p2-p4-risultati.md) |
| 2/12, P-2 + P-4 | muri con porte e finestre, spento / acceso | 26,4 / 26,8 ms; 36,8 / 36,1 FPS | idem |
| 2/12, P-2 + P-4 | casa + 10.000 linee, 10.188 selezionati | 173 / 182 ms; 5,7 / 5,5 FPS | idem |
| 4/12, menu | apertura di menu e sottomenu | ridimensionamenti 3.385 → 233 ms; richiesta `size` 33,3 → 12,3 ms; "i menu ora sono reattivi" | [menu-regressione-analisi.md](menu-regressione-analisi.md) |
| 5/12, P-7 A | casa + 10.000 linee, 10.188 selezionati, acceso | pianta ricostruita 101,9 → 79,6 ms; colonna di sinistra 27,7 → 0,6 ms | [p7a-risultati.md](p7a-risultati.md) |
| 5/12, P-5 | stesso progetto, vista 3D aperta | vista 3D 79,9 → 9,6 ms con OSNAP spento (Snap 3D 49,3 → 0,00 ms); fotogramma 207,5 → 145,2 ms | [p5-risultati.md](p5-risultati.md) |
| 5/12, B-0 (formato 6, DF-1) | stesso progetto, schermo 2560 × 1600 a 165 Hz | 134 ms tra fotogrammi; 4 clic su 4 presi al primo colpo | [../difetti-prioritari.md](../difetti-prioritari.md) |
| 6/12, B-2 | 7.684 elementi di disegno e 6 muri | latenza interna 4,9 ms; nessuna pianta ricostruita intera | [p7-b2-risultati.md](p7-b2-risultati.md) |
| 6/12 (usato in P-6) | stesso rapporto | intervallo tra fotogrammi 6,1 ms (165 Hz); latenza interna circa 5 ms; attesa del VSync circa 1 ms | [p6-risultati.md](p6-risultati.md) |

Collaudi senza rapporto numerico (esito dell'utente): B-1, B-S (5/12);
B-3, B-4 (6/12); B-5, P-6, CG-1 (7/12): tutte le verifiche superate.

**In sintesi sul PC dell'utente:** il trascinamento delle 640 linee è
passato da 20,6 a 56 fotogrammi al secondo e la latenza interna da 46,6
a 16,7 ms (2/12); nei collaudi successivi l'interfaccia lavora a 165 Hz
con circa 5 ms di latenza interna. Dopo il 2/12 non c'è un rapporto
numerico sul progetto grande con 10.000 elementi selezionati: le fasi B
lo hanno cambiato molto nei banchi (§1), e una registrazione nel
collaudo finale lo confermerebbe (voce 8 della checklist, [collaudo-finale-esito.md](collaudo-finale-esito.md), §11).

## 3. Che cosa non è mai stato misurato

- Il tempo della scheda grafica (in entrambe le fonti).
- La latenza fisica, dal mouse alla luce dello schermo (servirebbe uno
  strumento esterno).
- DirectX 12 e OpenGL sul PC dell'utente (solo Vulkan, la scelta
  automatica).
- Schede grafiche diverse da Intel UHD.

## 4. Controllo finale delle prestazioni (7/12, versione 9ee032f)

Ambiente di sviluppo, una sola misura completa dei 29 banchi permanenti
più quattro giri dei banchi di zoom e pan di B-5: tutti superati; i 51
casi in comune con la misura del 3/12 sono uguali o più rapidi (il
peggiore +3%, nel rumore); i casi delle fasi B e P-6 sono uguali o
migliori dei valori dei loro documenti. Tabelle in
[collaudo-finale-esito.md](collaudo-finale-esito.md), §8.

Sul PC dell'utente non c'è una misura nuova: la voce 8 della checklist
conclusiva (rapporto di diagnostica sul progetto grande) colmerebbe il
confronto mancante dal 2/12.
