# P-3, W-1, W-2, W-3: risultati (dicembre 2026)

Ogni intervento ha il suo commit e le sue misure, prese con gli stessi
banchi nelle stesse condizioni (profilo `fast`, finestra 3840 × 2160 al
150%, `BENCH_SCREEN=3840x2160x1.5`, un banco alla volta, nient'altro in
esecuzione). Sono tempi di CPU, misurati qui su Linux senza GPU vera. Sul
PC dell'utente i valori assoluti sono diversi; contano i rapporti.

Dati grezzi:
[misure-grezze/prima-p3-f3dc265.txt](misure-grezze/prima-p3-f3dc265.txt),
[misure-grezze/dopo-p3-3cf1a28.txt](misure-grezze/dopo-p3-3cf1a28.txt).
CSV: [misure/](misure/). Tabella generata con
`python3 prove/confronta-banchi.py prima.csv dopo.csv`.

## P-3: col mouse fermo l'anteprima non si rifà (commit 3cf1a28)

**Causa (C-2).** Ogni fotogramma la modifica provvisoria toglieva il passo
dell'anteprima e lo rifaceva identico. Il modello cambiava revisione e
l'app chiedeva subito un altro fotogramma, all'infinito, anche col mouse
fermo.

**Correzione.** È una sola, comune a tutti i comandi che seguono il
mouse: Sposta, Ruota, Scala, Specchia, Offset, maniglie, Duplica, copie
con Ctrl. La modifica provvisoria ricorda cosa ha mostrato. Se le si
chiede di nuovo la stessa cosa e il modello è rimasto come l'ha
lasciato, non rifà nulla. Tutto il resto rifà l'anteprima come prima:
- un tasto (Shift, X/Y/Z, Ctrl);
- un numero scritto, Backspace, Esc;
- lo snap;
- zoom e pan;
- Annulla e Ripeti, il cambio di progetto.

**Col mouse fermo**, durante Sposta: fotogrammi in cui il modello è
cambiato.

| Scenario | Prima (f3dc265) | Dopo (3cf1a28) |
|---|---|---|
| 640 linee, progetto vuoto | 123 su 123 | 0 su 123 |
| Muri con porte e finestre | 123 su 123 | 0 su 123 |
| Casa + 10.000 linee, linee e muri selezionati | 87 su 87 e 54 su 54 | 0 su 123 |

**Tempo per fotogramma col mouse fermo** (nell'app vera, a riposo, i
fotogrammi non vengono più disegnati affatto; il banco li disegna lo
stesso per misurarli):

| Scenario | OSNAP | Prima | Dopo |
|---|---|---|---|
| 640 linee, progetto vuoto | spento | 8,75 ms | 2,50 ms |
| 640 linee, progetto vuoto | acceso | 8,23 ms | 2,28 ms |
| Muri con porte e finestre | spento | 34,9 ms | 4,5 ms |
| Muri con porte e finestre | acceso | 33,1 ms | 4,8 ms |
| Casa + 10.000 linee | spento | 246 ms | 19,7 ms |
| Casa + 10.000 linee | acceso | 245 ms | 22,3 ms |

**Col mouse in movimento** (Sposta): nessuna differenza, come previsto.
Ogni movimento cambia davvero l'anteprima. Le differenze fino al ±10% tra
le due serie sono rumore: compaiono in tutti e due i sensi.

**Ruota, Scala, Ruota il gruppo BIM, trascina un muro (maniglia):** da 5,6
a 7,7 volte più veloci. In questi banchi il mouse si muove, ma spesso il
risultato non cambia: l'angolo avanza a gradi interi e la maniglia del
muro scorre lungo il muro. Anche lì l'anteprima veniva rifatta identica.
Sono guadagni veri, ma valgono solo per i fotogrammi in cui il risultato
non cambia: non vanno letti come "Ruota è 7 volte più veloce".

**Cosa resta.**
- Durante il trascinamento di una maniglia, `handles.rs` chiede comunque
  un fotogramma dopo l'altro. Ora il modello non cambia più, ma i
  fotogrammi continuano. Non l'ho toccato: è un'altra causa e non è un
  aggiornamento del modello. Il test lo registra come comportamento noto.
- Lo snap di tracciamento che si aggancia restando fermi su un punto
  chiedeva già da solo un fotogramma dopo la pausa (correzione MU21), quindi non
  dipendeva dal ciclo continuo e funziona anche ora.

**Test permanenti** (in `bench_tests::still_preview` e `modal::tests`):
- `a_still_mouse_shows_the_same_and_every_change_shows`: Sposta su muri con
  porte, finestre e 20 linee. Shift, asse X, `2`, `2.5m`, Backspace, Esc,
  OSNAP, copie con Ctrl, copie con `1m`, zoom, pan, Annulla e Ripeti
  durante il comando, ancora il mouse, Esc, Esc. A ogni passo il modello,
  le pile di annullamento, lo spostamento e le copie sono identici a
  quelli ottenuti rifacendo l'anteprima ogni fotogramma (interruttore di
  test `ALWAYS_UPDATE`). A mouse fermo il modello non cambia e l'app torna
  a riposo. Esc restituisce il progetto.
- `every_edit_that_follows_the_pointer_rests_with_it`: lo stesso per copie
  di Sposta, Ruota, Scala, Duplica, Specchia con e senza copie, maniglia.
- `a_placed_move_undoes_and_redoes_as_before`: posato, annullato,
  ripetuto.
- `a_live_edit_asked_the_same_again_keeps_it_only_if_nothing_else_changed`:
  dopo un Annulla esterno o un passo di altri sopra, la stessa richiesta
  fallisce senza toccare nulla, come prima. Dopo Ripeti mostra quanto
  chiesto. Libero dalle giunzioni, i muri collegati non seguono.

Offset non ha una prova sua: usa lo stesso meccanismo delle copie dello
Specchia, che è provato.

**Guasti intenzionali** (tutti rilevati dai test):

| Guasto | Rilevato da |
|---|---|
| senza confronto della richiesta | 3 test su 3 dell'interfaccia |
| chiave delle copie sempre uguale | copie di Sposta; "copies, typed 1m" |
| senza controllo della revisione **e** del passo | `a_live_edit_asked_the_same_again…` |
| solo senza revisione, o solo senza passo | nessuno: i due controlli sono ridondanti (chiunque cambi il modello aggiunge o toglie un passo), ciascuno basta |
| copie senza controllo del passo e della revisione | `copies_left_behind_stay_when_the_next_copies_are_cancelled` |
| senza il confronto "libero dalle giunzioni" | `a_live_edit_asked_the_same_again…` |

**Controlli:** `cargo fmt --check`, `clippy -D warnings`, `cargo test
--workspace`: tutti verdi.

### Tabella completa P-3 (prima f3dc265 → dopo 3cf1a28)

Nota sui "Progetto grande (24 copie)": 10-11 s per fotogramma, prima e
dopo. È il costo della pianta ricostruita su 3.760 elementi BIM col mouse
in movimento, uno dei temi del piano P-7.

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Scena 3D costruita dal modello (CPU) | no | 10640 | 0 | 40.42 | 39.96 | ×1.0 | 0.00 → 0.00 | 0.00 → 0.00 |
| Ruota 1 muro | sì | 640 | 1 | 35.03 | 4.83 | ×7.3 | 0.00 → 0.00 | 2.95 → 1.65 |
| Scala 1 muro | sì | 640 | 1 | 34.06 | 4.40 | ×7.7 | 0.00 → 0.00 | 2.96 → 1.59 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 36.03 | 34.34 | ×1.0 | 0.00 → 0.00 | 2.99 → 2.90 |
| Diagnostica spenta: Sposta 1 muro | sì | 640 | 1 | 32.64 | 33.74 | ×1.0 | 0.00 → 0.00 | 2.81 → 2.84 |
| Diagnostica attiva: Sposta 1 muro | sì | 640 | 1 | 33.32 | 33.42 | ×1.0 | 0.00 → 0.00 | 2.84 → 2.83 |
| Diagnostica spenta: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 208.88 | 221.56 | ×0.9 | 0.00 → 0.00 | 1.33 → 1.28 |
| Diagnostica attiva: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 218.25 | 219.84 | ×1.0 | 0.00 → 0.00 | 1.36 → 1.27 |
| Disegna un muro (elastico) | sì | 640 | 0 | 2.69 | 2.67 | ×1.0 | 0.00 → 0.00 | 0.27 → 0.25 |
| Disegna una polilinea (elastico) | sì | 640 | 0 | 3.52 | 3.31 | ×1.1 | 0.00 → 0.00 | 0.29 → 0.27 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 28.95 | 5.13 | ×5.6 | 0.00 → 0.00 | 2.96 → 1.60 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 2.46 | 2.36 | ×1.0 | 0.00 → 0.00 | 0.13 → 0.14 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 203.74 | 208.86 | ×1.0 | 0.14 → 0.12 | 1.09 → 1.02 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 2.43 | 2.60 | ×0.9 | 0.00 → 0.00 | 0.14 → 0.15 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 204.05 | 207.23 | ×1.0 | 0.13 → 0.12 | 1.12 → 1.02 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 3.63 | 3.42 | ×1.1 | 0.01 → 0.00 | 0.18 → 0.15 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 216.01 | 210.78 | ×1.0 | 0.14 → 0.13 | 1.16 → 1.09 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 4.33 | 4.05 | ×1.1 | 0.01 → 0.01 | 0.19 → 0.17 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 214.62 | 210.50 | ×1.0 | 0.15 → 0.13 | 1.20 → 1.10 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 11.20 | 10.14 | ×1.1 | 0.02 → 0.01 | 0.34 → 0.30 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 228.72 | 232.56 | ×1.0 | 0.17 → 0.15 | 1.44 → 1.25 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 13.90 | 12.55 | ×1.1 | 0.03 → 0.02 | 0.42 → 0.39 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 221.11 | 226.28 | ×1.0 | 0.17 → 0.15 | 1.40 → 1.31 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 73.75 | 70.72 | ×1.0 | 0.14 → 0.12 | 1.60 → 1.46 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 262.43 | 235.28 | ×1.1 | 0.26 → 0.23 | 2.67 → 2.17 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 192.00 | 173.84 | ×1.1 | 0.28 → 0.25 | 3.44 → 3.09 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 255.42 | 245.73 | ×1.0 | 0.33 → 0.30 | 3.68 → 3.44 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 2.70 | 2.89 | ×0.9 | 0.00 → 0.00 | 0.16 → 0.19 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 8.53 | 7.61 | ×1.1 | 0.01 → 0.01 | 0.28 → 0.24 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 52.08 | 47.48 | ×1.1 | 0.05 → 0.05 | 0.39 → 0.37 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 48.81 | 51.03 | ×1.0 | 0.05 → 0.05 | 0.41 → 0.42 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 52.84 | 52.69 | ×1.0 | 0.07 → 0.07 | 0.58 → 0.56 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 2.47 | 2.35 | ×1.0 | 0.00 → 0.00 | 0.13 → 0.12 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 206.10 | 228.59 | ×0.9 | 0.12 → 0.12 | 1.05 → 1.12 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 2.60 | 2.40 | ×1.1 | 0.00 → 0.00 | 0.16 → 0.13 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 211.06 | 220.24 | ×1.0 | 0.13 → 0.12 | 1.12 → 1.07 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 3.58 | 4.23 | ×0.8 | 0.01 → 0.01 | 0.16 → 0.20 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 209.67 | 217.76 | ×1.0 | 0.13 → 0.13 | 1.10 → 1.10 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 4.13 | 4.07 | ×1.0 | 0.01 → 0.01 | 0.17 → 0.17 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 218.87 | 209.17 | ×1.0 | 0.13 → 0.13 | 1.11 → 1.11 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 9.45 | 9.33 | ×1.0 | 0.01 → 0.01 | 0.29 → 0.27 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 208.41 | 222.08 | ×0.9 | 0.14 → 0.15 | 1.21 → 1.24 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 12.14 | 14.40 | ×0.8 | 0.02 → 0.03 | 0.36 → 0.45 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 210.97 | 236.65 | ×0.9 | 0.14 → 0.15 | 1.27 → 1.35 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 62.53 | 65.64 | ×1.0 | 0.12 → 0.12 | 1.32 → 1.39 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 247.86 | 226.75 | ×1.1 | 0.23 → 0.21 | 2.32 → 2.17 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 170.23 | 163.87 | ×1.0 | 0.25 → 0.25 | 2.95 → 2.95 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 246.09 | 258.48 | ×1.0 | 0.29 → 0.28 | 3.46 → 3.49 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 2.53 | 3.66 | ×0.7 | 0.00 → 0.00 | 0.14 → 0.20 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 7.55 | 7.87 | ×1.0 | 0.01 → 0.01 | 0.24 → 0.25 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 47.60 | 47.33 | ×1.0 | 0.05 → 0.05 | 0.34 → 0.35 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 48.43 | 50.85 | ×1.0 | 0.05 → 0.05 | 0.39 → 0.42 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 54.22 | 54.33 | ×1.0 | 0.07 → 0.07 | 0.57 → 0.57 |
| Sposta 1 muro | no | 640 | 1 | 32.21 | 32.26 | ×1.0 | 0.01 → 0.01 | 2.82 → 2.81 |
| Sposta i muri del piano terra | no | 640 | 13 | 32.60 | 33.53 | ×1.0 | 0.02 → 0.02 | 2.92 → 2.96 |
| Sposta 1 muro | sì | 640 | 1 | 33.52 | 32.50 | ×1.0 | 0.01 → 0.01 | 2.88 → 2.82 |
| Sposta i muri del piano terra | sì | 640 | 13 | 34.58 | 32.09 | ×1.1 | 0.02 → 0.02 | 3.01 → 2.85 |
| Muri semplici: 1 muro | no | 18 | 1 | 2.81 | 2.83 | ×1.0 | 0.00 → 0.00 | 0.26 → 0.26 |
| Muri semplici: tutti | no | 18 | 14 | 2.53 | 2.52 | ×1.0 | 0.00 → 0.00 | 0.27 → 0.27 |
| Muri multistrato: 1 muro | no | 109 | 1 | 4.87 | 5.40 | ×0.9 | 0.00 → 0.00 | 0.30 → 0.32 |
| Muri multistrato: tutti | no | 109 | 5 | 4.69 | 4.82 | ×1.0 | 0.00 → 0.00 | 0.32 → 0.33 |
| Muri con porte e finestre | no | 640 | 35 | 31.49 | 32.59 | ×1.0 | 0.01 → 0.01 | 2.89 → 2.96 |
| Muro con giunzione (il vicino segue) | no | 640 | 1 | 31.46 | 31.55 | ×1.0 | 0.01 → 0.01 | 2.85 → 2.82 |
| Solai e coperture | no | 640 | 8 | 29.86 | 30.31 | ×1.0 | 0.01 → 0.01 | 0.44 → 0.45 |
| Gruppo misto BIM | no | 640 | 130 | 33.79 | 33.47 | ×1.0 | 0.02 → 0.02 | 3.02 → 2.96 |
| Ruota il gruppo misto BIM | no | 640 | 130 | 35.43 | 4.72 | ×7.5 | 0.02 → 0.01 | 2.96 → 1.65 |
| Progetto grande (24 copie): 1 muro | no | 3760 | 1 | 10674.16 | 10671.55 | ×1.0 | 0.42 → 0.39 | 46.05 → 46.57 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | no | 3760 | 3250 | 10422.71 | 10590.44 | ×1.0 | 0.53 → 0.55 | 51.10 → 49.84 |
| Muri semplici: 1 muro | sì | 18 | 1 | 3.14 | 3.13 | ×1.0 | 0.00 → 0.00 | 0.29 → 0.29 |
| Muri semplici: tutti | sì | 18 | 14 | 2.67 | 2.93 | ×0.9 | 0.00 → 0.00 | 0.27 → 0.30 |
| Muri multistrato: 1 muro | sì | 109 | 1 | 5.07 | 5.49 | ×0.9 | 0.00 → 0.00 | 0.29 → 0.34 |
| Muri multistrato: tutti | sì | 109 | 5 | 4.78 | 4.83 | ×1.0 | 0.00 → 0.00 | 0.31 → 0.32 |
| Muri con porte e finestre | sì | 640 | 35 | 33.33 | 33.80 | ×1.0 | 0.02 → 0.02 | 2.97 → 3.04 |
| Muro con giunzione (il vicino segue) | sì | 640 | 1 | 33.81 | 34.95 | ×1.0 | 0.01 → 0.01 | 2.98 → 3.08 |
| Solai e coperture | sì | 640 | 8 | 32.39 | 31.45 | ×1.0 | 0.01 → 0.01 | 0.48 → 0.46 |
| Gruppo misto BIM | sì | 640 | 130 | 33.94 | 33.84 | ×1.0 | 0.02 → 0.02 | 2.98 → 3.01 |
| Ruota il gruppo misto BIM | sì | 640 | 130 | 37.90 | 5.86 | ×6.5 | 0.02 → 0.02 | 3.04 → 1.78 |
| Progetto grande (24 copie): 1 muro | sì | 3760 | 1 | 10500.52 | 11286.97 | ×0.9 | 0.40 → 0.42 | 46.73 → 48.08 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | sì | 3760 | 3250 | 10741.48 | 11532.90 | ×0.9 | 0.55 → 0.60 | 51.59 → 57.75 |
| Sposta 640 linee, progetto vuoto, mouse fermo | no | 644 | 640 | 8.75 | 2.50 | ×3.5 | 0.01 → 0.01 | 0.28 → 0.24 |
| Muri con porte e finestre, mouse fermo | no | 640 | 35 | 34.88 | 4.49 | ×7.8 | 0.02 → 0.01 | 2.94 → 1.70 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | no | 10640 | 10035 | 246.40 | 19.67 | ×12.5 | 0.33 → 0.30 | 5.11 → 2.94 |
| Sposta 640 linee, progetto vuoto, mouse fermo | sì | 644 | 640 | 8.23 | 2.28 | ×3.6 | 0.01 → 0.01 | 0.26 → 0.23 |
| Muri con porte e finestre, mouse fermo | sì | 640 | 35 | 33.06 | 4.78 | ×6.9 | 0.02 → 0.01 | 2.86 → 1.71 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | sì | 10640 | 10035 | 244.97 | 22.29 | ×11.0 | 0.31 → 0.33 | 5.02 → 3.12 |
| Pan (tasto centrale) | sì | 10640 | 0 | 4.36 | 4.52 | ×1.0 | 0.00 → 0.00 | 0.32 → 0.34 |
| Zoom (rotellina) | sì | 10640 | 0 | 4.03 | 4.47 | ×0.9 | 0.00 → 0.00 | 0.31 → 0.36 |
| Selezione a finestra | sì | 10640 | 438 | 5.78 | 6.78 | ×0.9 | 0.00 → 0.00 | 0.30 → 0.37 |

## W-1: colonna di sinistra rifatta solo quando cambia ciò che mostra (commit 20c6e80)

**Cause.** Due, scoperte misurando le parti della colonna con una copia
isolata del codice:
1. Ogni riga di un oggetto (arredi, impianti) ricalcolava la numerazione
   dei tipi di tutto il progetto, una volta per riga. Delle 39-59 ms
   per rifare la colonna con 10.000 linee, 36-55 ms erano questo.
2. La colonna si rifaceva a ogni revisione del modello, cioè a ogni
   fotogramma di un trascinamento. Durante il trascinamento di una
   maniglia invece restava congelata senza condizioni, e le marche
   numerate per posizione potevano restare vecchie.

**Correzione.**
1. I tipi si numerano una volta per costruzione
   (`marks::object_mark_among`).
2. Il modello tiene una "revisione dell'elenco". Si muove quando entra
   o esce un elemento, o quando ne cambiano nome, marca, tipo o classe.
   Si muove anche a ogni modifica di ciò che ordina o nomina altri
   elementi (livelli, viste, tavole, crop box, regole di numerazione,
   tipi, materiali, stili). Non si muove per una modifica che solo
   sposta o forma un elemento, di qualunque tipo.
3. Le marche numerate per posizione si ricalcolano e si confrontano a
   ogni revisione (circa 1 ms con 10.000 linee): se cambiano, la colonna
   si rifà.
4. Niente più congelamento: la colonna mostra sempre lo stato vero.

**Parti della colonna, prova isolata** (copia del codice, mai nel
programma; profilo fast):

| Progetto | Prima | Dopo la correzione 1 |
|---|---|---|
| Casa | 4,95 ms | 2,88 ms |
| Casa + 640 linee selezionate | 8,92 ms | 4,29 ms |
| Casa + 10.000 linee selezionate | 39,3 ms | 5,13 ms |
| Casa + 10.000 linee, nessuna selezionata | 58,7 ms | 5,99 ms |

**Banchi** (prima = dopo P-3, 3cf1a28; dopo = 20c6e80; dati in
[misure-grezze/dopo-w1-20c6e80.txt](misure-grezze/dopo-w1-20c6e80.txt)).
"Pannelli web" comprende la colonna di sinistra.

| Scenario (OSNAP spento) | Pannelli web prima → dopo | Fotogramma prima → dopo |
|---|---|---|
| Sposta 1 linea su 10.000 | 37,6 → 2,6 ms | 209 → 168 ms |
| Sposta 160 linee su 10.000 | 38,0 → 2,7 ms | 211 → 174 ms |
| Sposta 640 linee su 10.000 | 41,0 → 3,0 ms | 233 → 171 ms |
| Sposta 1000 linee su 10.000 | 40,9 → 2,9 ms | 226 → 172 ms |
| Sposta 10.000 linee su 10.000 | 37,9 → 3,4 ms | 246 → 211 ms |
| Sposta 100 polilinee su 1.000 | 10,4 → 1,9 ms | 51 → 42 ms |
| Sposta 1 muro (casa) | 6,2 → 1,5 ms | 32,3 → 29,0 ms |
| Sposta 640 linee, progetto vuoto | 0,25 → 0,35 ms | 7,6 → 5,8 ms |

Con OSNAP acceso i rapporti sono gli stessi (tabella completa sotto).
Casi peggiorati, da leggere come rumore:
- Ruota, Scala e trascina un muro: 0,6-1,5 ms in più. Il pannello non
  cambia (1,0 ms prima e dopo), e la differenza sta in altre sezioni.
- Mouse fermo: si muove in tutti e due i sensi.

**Test permanenti.**
- `the_left_column_is_built_again_exactly_when_what_it_shows_changes`:
  passo per passo, dice quando la colonna si rifà e quando no.
- In tutti i test `left_state` controlla da sé, a ogni chiamata, che la
  colonna tenuta sia identica a quella rifatta da zero.
- `every_row_shows_its_elements_mark`: casa arredata.
- `the_listing_revision_moves_only_for_what_lists_show`
  (creabim-core).

**Guasti intenzionali, tutti rilevati:**
- marche degli oggetti prese dalla tabella sbagliata;
- revisione dell'elenco mai mossa;
- nome non confrontato;
- marche non ricontrollate dopo uno spostamento;
- livelli trattati come geometria;
- progetto tolto dalla chiave. Questo all'inizio non veniva colto: ho
  aggiunto al test due progetti appena letti, che hanno entrambi
  revisione 0.

### Tabella completa W-1 (3cf1a28 → 20c6e80)

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Ruota 1 muro | sì | 640 | 1 | 4.83 | 5.41 | ×0.9 | 0.00 → 0.00 | 1.65 → 1.68 |
| Scala 1 muro | sì | 640 | 1 | 4.40 | 4.97 | ×0.9 | 0.00 → 0.00 | 1.59 → 1.55 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 34.34 | 32.45 | ×1.1 | 0.00 → 0.00 | 2.90 → 3.12 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 5.13 | 6.68 | ×0.8 | 0.00 → 0.00 | 1.60 → 1.64 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 2.36 | 1.87 | ×1.3 | 0.00 → 0.00 | 0.14 → 0.12 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 208.86 | 168.42 | ×1.2 | 0.12 → 0.13 | 1.02 → 0.96 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 2.60 | 2.01 | ×1.3 | 0.00 → 0.00 | 0.15 → 0.16 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 207.23 | 169.50 | ×1.2 | 0.12 → 0.13 | 1.02 → 1.01 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 3.42 | 2.92 | ×1.2 | 0.00 → 0.00 | 0.15 → 0.16 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 210.78 | 168.52 | ×1.3 | 0.13 → 0.14 | 1.09 → 1.05 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 4.05 | 3.44 | ×1.2 | 0.01 → 0.01 | 0.17 → 0.19 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 210.50 | 173.63 | ×1.2 | 0.13 → 0.15 | 1.10 → 1.12 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 10.14 | 7.58 | ×1.3 | 0.01 → 0.01 | 0.30 → 0.29 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 232.56 | 170.76 | ×1.4 | 0.15 → 0.16 | 1.25 → 1.18 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 12.55 | 11.28 | ×1.1 | 0.02 → 0.03 | 0.39 → 0.41 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 226.28 | 171.85 | ×1.3 | 0.15 → 0.17 | 1.31 → 1.23 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 70.72 | 61.84 | ×1.1 | 0.12 → 0.13 | 1.46 → 1.33 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 235.28 | 182.95 | ×1.3 | 0.23 → 0.23 | 2.17 → 1.99 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 173.84 | 164.99 | ×1.1 | 0.25 → 0.27 | 3.09 → 3.07 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 245.73 | 210.64 | ×1.2 | 0.30 → 0.32 | 3.44 → 3.35 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 2.89 | 1.97 | ×1.5 | 0.00 → 0.01 | 0.19 → 0.14 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 7.61 | 5.78 | ×1.3 | 0.01 → 0.01 | 0.24 → 0.24 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 47.48 | 41.17 | ×1.2 | 0.05 → 0.05 | 0.37 → 0.35 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 51.03 | 42.44 | ×1.2 | 0.05 → 0.05 | 0.42 → 0.39 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 52.69 | 44.78 | ×1.2 | 0.07 → 0.07 | 0.56 → 0.54 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 2.35 | 1.95 | ×1.2 | 0.00 → 0.00 | 0.12 → 0.12 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 228.59 | 168.04 | ×1.4 | 0.12 → 0.13 | 1.12 → 1.00 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 2.40 | 2.23 | ×1.1 | 0.00 → 0.00 | 0.13 → 0.15 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 220.24 | 179.85 | ×1.2 | 0.12 → 0.14 | 1.07 → 1.09 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 4.23 | 2.86 | ×1.5 | 0.01 → 0.01 | 0.20 → 0.16 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 217.76 | 173.66 | ×1.3 | 0.13 → 0.15 | 1.10 → 1.13 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 4.07 | 3.44 | ×1.2 | 0.01 → 0.01 | 0.17 → 0.17 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 209.17 | 177.42 | ×1.2 | 0.13 → 0.15 | 1.11 → 1.13 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 9.33 | 10.93 | ×0.9 | 0.01 → 0.02 | 0.27 → 0.42 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 222.08 | 181.62 | ×1.2 | 0.15 → 0.16 | 1.24 → 1.22 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 14.40 | 12.04 | ×1.2 | 0.03 → 0.03 | 0.45 → 0.44 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 236.65 | 188.38 | ×1.3 | 0.15 → 0.17 | 1.35 → 1.28 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 65.64 | 62.89 | ×1.0 | 0.12 → 0.13 | 1.39 → 1.37 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 226.75 | 182.66 | ×1.2 | 0.21 → 0.23 | 2.17 → 1.96 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 163.87 | 168.80 | ×1.0 | 0.25 → 0.28 | 2.95 → 3.13 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 258.48 | 213.64 | ×1.2 | 0.28 → 0.31 | 3.49 → 3.36 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 3.66 | 2.97 | ×1.2 | 0.00 → 0.00 | 0.20 → 0.20 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 7.87 | 7.32 | ×1.1 | 0.01 → 0.01 | 0.25 → 0.35 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 47.33 | 42.42 | ×1.1 | 0.05 → 0.05 | 0.35 → 0.35 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 50.85 | 42.64 | ×1.2 | 0.05 → 0.06 | 0.42 → 0.40 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 54.33 | 44.85 | ×1.2 | 0.07 → 0.07 | 0.57 → 0.56 |
| Sposta 1 muro | no | 640 | 1 | 32.26 | 29.01 | ×1.1 | 0.01 → 0.01 | 2.81 → 3.03 |
| Sposta i muri del piano terra | no | 640 | 13 | 33.53 | 30.25 | ×1.1 | 0.02 → 0.02 | 2.96 → 3.11 |
| Sposta 1 muro | sì | 640 | 1 | 32.50 | 30.84 | ×1.1 | 0.01 → 0.01 | 2.82 → 3.08 |
| Sposta i muri del piano terra | sì | 640 | 13 | 32.09 | 32.30 | ×1.0 | 0.02 → 0.02 | 2.85 → 3.28 |
| Sposta 640 linee, progetto vuoto, mouse fermo | no | 644 | 640 | 2.50 | 2.21 | ×1.1 | 0.01 → 0.01 | 0.24 → 0.24 |
| Muri con porte e finestre, mouse fermo | no | 640 | 35 | 4.49 | 3.99 | ×1.1 | 0.01 → 0.01 | 1.70 → 1.57 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | no | 10640 | 10035 | 19.67 | 18.77 | ×1.0 | 0.30 → 0.29 | 2.94 → 2.92 |
| Sposta 640 linee, progetto vuoto, mouse fermo | sì | 644 | 640 | 2.28 | 3.01 | ×0.8 | 0.01 → 0.01 | 0.23 → 0.32 |
| Muri con porte e finestre, mouse fermo | sì | 640 | 35 | 4.78 | 5.24 | ×0.9 | 0.01 → 0.01 | 1.71 → 1.86 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | sì | 10640 | 10035 | 22.29 | 19.14 | ×1.2 | 0.33 → 0.27 | 3.12 → 2.83 |

## W-2: lo stato della colonna di sinistra non si riscrive né si confronta a vuoto (commit 8f29b9e)

**Causa.** Ogni fotogramma l'albero della colonna veniva copiato dalla
cache (0,6-2,8 ms), poi scritto in testo JSON (122-216 kB) e confrontato
col testo già inviato. Questo succedeva anche quando la colonna non era
cambiata.

**Correzione.** La colonna si scrive in testo una sola volta, quando si
rifà, e riceve un numero di versione nuovo. Se la versione è quella già
inviata non si copia, non si scrive e non si confronta nulla. Se è
nuova si confronta il testo, e lo si invia solo se è cambiato. Gli altri
pannelli (barra in alto, barra di stato, navigazione) sono piccoli e
restano come prima. Dopo il ricaricamento di una pagina si dimentica
anche la versione.

**Banchi** (prima = 20c6e80, dopo = 8f29b9e; dati in
[misure-grezze/dopo-w2-8f29b9e.txt](misure-grezze/dopo-w2-8f29b9e.txt)):

| Scenario | Pannelli web prima → dopo |
|---|---|
| Sposta 1-1000 linee su 10.000 | 2,5-3,1 → 1,0-1,1 ms |
| Sposta 10.000 linee su 10.000 | 3,5 → 1,6-1,7 ms |
| Sposta 1 muro, muri del piano terra (casa) | 1,5-1,7 → 0,4 ms |
| Ruota, Scala, Duplica 1 muro | 1,0-1,4 → 0,3-0,4 ms |
| Sposta 640 linee, progetto vuoto | 0,8-1,2 → 0,3 ms |
| Mouse fermo, muri con porte e finestre | 0,95-1,2 → 0,26 ms |

Sul fotogramma intero il beneficio si vede nei progetti piccoli (640
linee nel progetto vuoto: da 5,8 a 5,0 ms). Con 10.000 linee resta nel
rumore (±10%), perché lì domina la pianta ricostruita (150-170 ms).

**Test permanenti.**
- `a_kept_state_is_sent_once_per_version_and_text`;
- `the_left_pane_is_sent_only_what_changed`;
- in tutti i test, verifica del testo tenuto contro quello rifatto da
  zero.

**Guasti intenzionali, tutti rilevati:**
- versione non rinnovata quando cambiano solo le marche. All'inizio non
  veniva colto: ho aggiunto il caso al test;
- testo non riscritto;
- `forget` che non dimentica la versione;
- testo di uno stato tenuto non confrontato.

### Tabella completa W-2 (20c6e80 → 8f29b9e)

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Ruota 1 muro | sì | 640 | 1 | 5.41 | 5.17 | ×1.0 | 0.00 → 0.00 | 1.68 → 2.03 |
| Scala 1 muro | sì | 640 | 1 | 4.97 | 3.94 | ×1.3 | 0.00 → 0.00 | 1.55 → 1.59 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 32.45 | 32.28 | ×1.0 | 0.00 → 0.00 | 3.12 → 3.12 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 6.68 | 5.73 | ×1.2 | 0.00 → 0.00 | 1.64 → 1.61 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 1.87 | 1.67 | ×1.1 | 0.00 → 0.00 | 0.12 → 0.12 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 168.42 | 169.84 | ×1.0 | 0.13 → 0.12 | 0.96 → 0.97 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 2.01 | 1.82 | ×1.1 | 0.00 → 0.00 | 0.16 → 0.14 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 169.50 | 161.81 | ×1.0 | 0.13 → 0.13 | 1.01 → 0.98 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 2.92 | 2.36 | ×1.2 | 0.00 → 0.01 | 0.16 → 0.15 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 168.52 | 169.34 | ×1.0 | 0.14 → 0.14 | 1.05 → 1.04 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 3.44 | 2.83 | ×1.2 | 0.01 → 0.01 | 0.19 → 0.16 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 173.63 | 167.56 | ×1.0 | 0.15 → 0.14 | 1.12 → 1.04 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 7.58 | 6.31 | ×1.2 | 0.01 → 0.01 | 0.29 → 0.27 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 170.76 | 166.22 | ×1.0 | 0.16 → 0.14 | 1.18 → 1.09 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 11.28 | 9.09 | ×1.2 | 0.03 → 0.02 | 0.41 → 0.35 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 171.85 | 170.59 | ×1.0 | 0.17 → 0.15 | 1.23 → 1.19 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 61.84 | 61.90 | ×1.0 | 0.13 → 0.12 | 1.33 → 1.37 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 182.95 | 189.46 | ×1.0 | 0.23 → 0.22 | 1.99 → 2.04 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 164.99 | 159.24 | ×1.0 | 0.27 → 0.26 | 3.07 → 3.05 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 210.64 | 208.48 | ×1.0 | 0.32 → 0.30 | 3.35 → 3.29 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 1.97 | 1.70 | ×1.2 | 0.01 → 0.00 | 0.14 → 0.14 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 5.78 | 4.96 | ×1.2 | 0.01 → 0.01 | 0.24 → 0.23 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 41.17 | 39.62 | ×1.0 | 0.05 → 0.05 | 0.35 → 0.32 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 42.44 | 41.39 | ×1.0 | 0.05 → 0.06 | 0.39 → 0.37 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 44.78 | 43.41 | ×1.0 | 0.07 → 0.07 | 0.54 → 0.53 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 1.95 | 1.88 | ×1.0 | 0.00 → 0.00 | 0.12 → 0.13 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 168.04 | 172.55 | ×1.0 | 0.13 → 0.12 | 1.00 → 0.98 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 2.23 | 1.87 | ×1.2 | 0.00 → 0.00 | 0.15 → 0.14 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 179.85 | 169.97 | ×1.1 | 0.14 → 0.12 | 1.09 → 0.97 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 2.86 | 2.48 | ×1.2 | 0.01 → 0.01 | 0.16 → 0.15 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 173.66 | 173.07 | ×1.0 | 0.15 → 0.14 | 1.13 → 1.07 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 3.44 | 2.81 | ×1.2 | 0.01 → 0.01 | 0.17 → 0.16 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 177.42 | 170.38 | ×1.0 | 0.15 → 0.14 | 1.13 → 1.00 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 10.93 | 6.33 | ×1.7 | 0.02 → 0.01 | 0.42 → 0.27 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 181.62 | 174.35 | ×1.0 | 0.16 → 0.15 | 1.22 → 1.15 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 12.04 | 9.58 | ×1.3 | 0.03 → 0.02 | 0.44 → 0.36 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 188.38 | 167.31 | ×1.1 | 0.17 → 0.15 | 1.28 → 1.14 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 62.89 | 63.38 | ×1.0 | 0.13 → 0.12 | 1.37 → 1.41 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 182.66 | 195.53 | ×0.9 | 0.23 → 0.23 | 1.96 → 2.10 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 168.80 | 184.90 | ×0.9 | 0.28 → 0.28 | 3.13 → 3.49 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 213.64 | 225.46 | ×0.9 | 0.31 → 0.32 | 3.36 → 3.55 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 2.97 | 1.77 | ×1.7 | 0.00 → 0.00 | 0.20 → 0.14 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 7.32 | 5.50 | ×1.3 | 0.01 → 0.01 | 0.35 → 0.26 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 42.42 | 51.91 | ×0.8 | 0.05 → 0.06 | 0.35 → 0.41 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 42.64 | 40.33 | ×1.1 | 0.06 → 0.06 | 0.40 → 0.36 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 44.85 | 42.94 | ×1.0 | 0.07 → 0.07 | 0.56 → 0.51 |
| Sposta 1 muro | no | 640 | 1 | 29.01 | 26.60 | ×1.1 | 0.01 → 0.01 | 3.03 → 2.79 |
| Sposta i muri del piano terra | no | 640 | 13 | 30.25 | 29.66 | ×1.0 | 0.02 → 0.02 | 3.11 → 3.09 |
| Sposta 1 muro | sì | 640 | 1 | 30.84 | 29.43 | ×1.0 | 0.01 → 0.01 | 3.08 → 2.96 |
| Sposta i muri del piano terra | sì | 640 | 13 | 32.30 | 28.50 | ×1.1 | 0.02 → 0.02 | 3.28 → 3.05 |
| Sposta 640 linee, progetto vuoto, mouse fermo | no | 644 | 640 | 2.21 | 1.25 | ×1.8 | 0.01 → 0.01 | 0.24 → 0.21 |
| Muri con porte e finestre, mouse fermo | no | 640 | 35 | 3.99 | 3.12 | ×1.3 | 0.01 → 0.01 | 1.57 → 1.61 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | no | 10640 | 10035 | 18.77 | 15.36 | ×1.2 | 0.29 → 0.24 | 2.92 → 2.73 |
| Sposta 640 linee, progetto vuoto, mouse fermo | sì | 644 | 640 | 3.01 | 1.32 | ×2.3 | 0.01 → 0.01 | 0.32 → 0.22 |
| Muri con porte e finestre, mouse fermo | sì | 640 | 35 | 5.24 | 3.39 | ×1.5 | 0.01 → 0.01 | 1.86 → 1.53 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | sì | 10640 | 10035 | 19.14 | 15.95 | ×1.2 | 0.27 → 0.24 | 2.83 → 2.62 |

## W-3: chiave della colonna confrontata senza scriverla in testo (commit 6a9ada7)

Per decidere se rifare la colonna, ogni fotogramma si scriveva in testo
la selezione intera. Ora la chiave si confronta campo per campo.

Misura isolata
([misure-grezze/w3-chiave-colonna-sinistra-isolata.txt](misure-grezze/w3-chiave-colonna-sinistra-isolata.txt)):

| Selezionati | Prima | Dopo |
|---|---|---|
| 640 | 0,039 ms | 0,0005 ms |
| 10.000 | 0,59 ms | 0,008 ms |

Il beneficio è confermato, ma piccolo: sta sotto il rumore dei banchi.
Il test della colonna ora cambia, uno alla volta, ciascuno dei 7 campi
della chiave. Togliendo dal confronto un campo qualsiasi, il test se ne
accorge (7 guasti intenzionali, tutti rilevati).

## Riepilogo: prima di P-3 (f3dc265) → dopo W-3 (6a9ada7)

Tutti i banchi, nelle stesse condizioni
([misure-grezze/finale-6a9ada7.txt](misure-grezze/finale-6a9ada7.txt)).

**Col mouse fermo** il modello non cambia più: 0 fotogrammi su 123 in
tutti gli scenari, contro 123 su 123 prima.

| Scenario | OSNAP | Prima | Dopo |
|---|---|---|---|
| Mouse fermo, 640 linee | spento / acceso | 8,8 / 8,2 ms | 1,7 / 1,3 ms |
| Mouse fermo, muri con porte e finestre | spento / acceso | 34,9 / 33,1 ms | 3,1 / 3,4 ms |
| Mouse fermo, casa + 10.000 linee | spento / acceso | 246 / 245 ms | 14,8 / 15,3 ms |
| Sposta 640 linee, progetto vuoto | spento | 8,5 ms | 5,0 ms |
| Sposta 1-1000 linee su 10.000 | spento | 204-229 ms | 170-179 ms |
| Sposta 10.000 linee su 10.000 | spento | 255 ms | 216 ms |
| Sposta 1 muro (casa) | spento | 32,2 ms | 26,8 ms |
| Gruppo misto BIM (130) | spento | 33,8 ms | 28,6 ms |
| Ruota il gruppo misto BIM | spento | 35,4 ms | 5,4 ms |
| Trascina un muro (maniglia) | acceso | 29,0 ms | 4,8 ms |
| Progetto grande BIM, 1 muro | spento | 10,7 s | 12,0 s (rumore, vedi sotto) |

**Valori da leggere con cautela.**
- "Scena 3D costruita dal modello": 40 → 64 ms. Non dipende da nessuna
  delle modifiche. Rifatto due volte di seguito sullo stesso eseguibile
  (6a9ada7) dà 42 e 66 ms: è rumore di questa macchina.
- Progetto grande BIM: 10,4-12,0 s in tutte le serie, prima e dopo. Lì
  la pianta ricostruita domina, e P-3 e W non la toccano: è il tema di
  P-7 ([p7-piano.md](p7-piano.md)).
- Ruota, Scala, maniglia: guadagni grandi solo perché nel banco il
  risultato spesso non cambia tra un fotogramma e l'altro (vedi P-3).

### Tabella completa (f3dc265 → 6a9ada7)

| Scenario | Snap | Elementi | Selezionati | Prima (ms) | Dopo (ms) | Rapporto | Esclusione snap prima → dopo | Colonna destra prima → dopo |
|---|---|---|---|---|---|---|---|---|
| Scena 3D costruita dal modello (CPU) | no | 10640 | 0 | 40.42 | 63.62 | ×0.6 | 0.00 → 0.00 | 0.00 → 0.00 |
| Ruota 1 muro | sì | 640 | 1 | 35.03 | 4.98 | ×7.0 | 0.00 → 0.00 | 2.95 → 2.30 |
| Scala 1 muro | sì | 640 | 1 | 34.06 | 3.22 | ×10.6 | 0.00 → 0.00 | 2.96 → 1.57 |
| Copia (Duplica) 1 muro | sì | 646 | 1 | 36.03 | 28.69 | ×1.3 | 0.00 → 0.00 | 2.99 → 2.91 |
| Diagnostica spenta: Sposta 1 muro | sì | 640 | 1 | 32.64 | 27.10 | ×1.2 | 0.00 → 0.00 | 2.81 → 2.85 |
| Diagnostica attiva: Sposta 1 muro | sì | 640 | 1 | 33.32 | 34.01 | ×1.0 | 0.00 → 0.00 | 2.84 → 3.81 |
| Diagnostica spenta: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 208.88 | 170.01 | ×1.2 | 0.00 → 0.00 | 1.33 → 1.19 |
| Diagnostica attiva: Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 218.25 | 173.56 | ×1.3 | 0.00 → 0.00 | 1.36 → 1.18 |
| Disegna un muro (elastico) | sì | 640 | 0 | 2.69 | 1.73 | ×1.6 | 0.00 → 0.00 | 0.27 → 0.25 |
| Disegna una polilinea (elastico) | sì | 640 | 0 | 3.52 | 2.14 | ×1.6 | 0.00 → 0.00 | 0.29 → 0.25 |
| Trascina un muro (maniglia) | sì | 640 | 1 | 28.95 | 4.77 | ×6.1 | 0.00 → 0.00 | 2.96 → 1.77 |
| Sposta 1 linee, progetto piccolo | no | 92 | 1 | 2.46 | 1.80 | ×1.4 | 0.00 → 0.00 | 0.13 → 0.12 |
| Sposta 1 linee su 10.000 | no | 10640 | 1 | 203.74 | 173.93 | ×1.2 | 0.14 → 0.12 | 1.09 → 1.03 |
| Sposta 10 linee, progetto piccolo | no | 101 | 10 | 2.43 | 2.63 | ×0.9 | 0.00 → 0.00 | 0.14 → 0.18 |
| Sposta 10 linee su 10.000 | no | 10640 | 10 | 204.05 | 170.07 | ×1.2 | 0.13 → 0.12 | 1.12 → 0.99 |
| Sposta 100 linee, progetto piccolo | no | 191 | 100 | 3.63 | 2.35 | ×1.5 | 0.01 → 0.00 | 0.18 → 0.15 |
| Sposta 100 linee su 10.000 | no | 10640 | 100 | 216.01 | 177.37 | ×1.2 | 0.14 → 0.14 | 1.16 → 1.07 |
| Sposta 160 linee, progetto piccolo | no | 251 | 160 | 4.33 | 4.30 | ×1.0 | 0.01 → 0.01 | 0.19 → 0.24 |
| Sposta 160 linee su 10.000 | no | 10640 | 160 | 214.62 | 174.71 | ×1.2 | 0.15 → 0.15 | 1.20 → 1.07 |
| Sposta 640 linee, progetto piccolo | no | 731 | 640 | 11.20 | 6.32 | ×1.8 | 0.02 → 0.01 | 0.34 → 0.27 |
| Sposta 640 linee su 10.000 | no | 10640 | 640 | 228.72 | 177.81 | ×1.3 | 0.17 → 0.15 | 1.44 → 1.14 |
| Sposta 1000 linee, progetto piccolo | no | 1091 | 1000 | 13.90 | 13.44 | ×1.0 | 0.03 → 0.03 | 0.42 → 0.52 |
| Sposta 1000 linee su 10.000 | no | 10640 | 1000 | 221.11 | 179.07 | ×1.2 | 0.17 → 0.15 | 1.40 → 1.26 |
| Sposta 5000 linee, progetto piccolo | no | 5091 | 5000 | 73.75 | 60.86 | ×1.2 | 0.14 → 0.12 | 1.60 → 1.33 |
| Sposta 5000 linee su 10.000 | no | 10640 | 5000 | 262.43 | 182.40 | ×1.4 | 0.26 → 0.22 | 2.67 → 1.96 |
| Sposta 10000 linee, progetto piccolo | no | 10091 | 10000 | 192.00 | 170.41 | ×1.1 | 0.28 → 0.27 | 3.44 → 3.15 |
| Sposta 10000 linee su 10.000 | no | 10640 | 10000 | 255.42 | 216.42 | ×1.2 | 0.33 → 0.31 | 3.68 → 3.31 |
| Sposta 160 linee, progetto vuoto | no | 164 | 160 | 2.70 | 1.63 | ×1.7 | 0.00 → 0.00 | 0.16 → 0.13 |
| Sposta 640 linee, progetto vuoto | no | 644 | 640 | 8.53 | 5.04 | ×1.7 | 0.01 → 0.01 | 0.28 → 0.24 |
| Sposta 1 polilinee su 1.000 | no | 1640 | 1 | 52.08 | 39.70 | ×1.3 | 0.05 → 0.05 | 0.39 → 0.33 |
| Sposta 100 polilinee su 1.000 | no | 1640 | 100 | 48.81 | 39.68 | ×1.2 | 0.05 → 0.06 | 0.41 → 0.36 |
| Sposta 1000 polilinee su 1.000 | no | 1640 | 1000 | 52.84 | 41.15 | ×1.3 | 0.07 → 0.07 | 0.58 → 0.51 |
| Sposta 1 linee, progetto piccolo | sì | 92 | 1 | 2.47 | 1.75 | ×1.4 | 0.00 → 0.00 | 0.13 → 0.12 |
| Sposta 1 linee su 10.000 | sì | 10640 | 1 | 206.10 | 164.77 | ×1.3 | 0.12 → 0.12 | 1.05 → 0.93 |
| Sposta 10 linee, progetto piccolo | sì | 101 | 10 | 2.60 | 1.89 | ×1.4 | 0.00 → 0.00 | 0.16 → 0.13 |
| Sposta 10 linee su 10.000 | sì | 10640 | 10 | 211.06 | 162.08 | ×1.3 | 0.13 → 0.12 | 1.12 → 0.94 |
| Sposta 100 linee, progetto piccolo | sì | 191 | 100 | 3.58 | 2.42 | ×1.5 | 0.01 → 0.00 | 0.16 → 0.15 |
| Sposta 100 linee su 10.000 | sì | 10640 | 100 | 209.67 | 171.53 | ×1.2 | 0.13 → 0.13 | 1.10 → 1.04 |
| Sposta 160 linee, progetto piccolo | sì | 251 | 160 | 4.13 | 3.05 | ×1.4 | 0.01 → 0.01 | 0.17 → 0.20 |
| Sposta 160 linee su 10.000 | sì | 10640 | 160 | 218.87 | 178.12 | ×1.2 | 0.13 → 0.14 | 1.11 → 1.04 |
| Sposta 640 linee, progetto piccolo | sì | 731 | 640 | 9.45 | 6.25 | ×1.5 | 0.01 → 0.01 | 0.29 → 0.27 |
| Sposta 640 linee su 10.000 | sì | 10640 | 640 | 208.41 | 175.53 | ×1.2 | 0.14 → 0.14 | 1.21 → 1.12 |
| Sposta 1000 linee, progetto piccolo | sì | 1091 | 1000 | 12.14 | 9.44 | ×1.3 | 0.02 → 0.02 | 0.36 → 0.36 |
| Sposta 1000 linee su 10.000 | sì | 10640 | 1000 | 210.97 | 162.49 | ×1.3 | 0.14 → 0.15 | 1.27 → 1.17 |
| Sposta 5000 linee, progetto piccolo | sì | 5091 | 5000 | 62.53 | 61.52 | ×1.0 | 0.12 → 0.12 | 1.32 → 1.33 |
| Sposta 5000 linee su 10.000 | sì | 10640 | 5000 | 247.86 | 181.87 | ×1.4 | 0.23 → 0.23 | 2.32 → 1.96 |
| Sposta 10000 linee, progetto piccolo | sì | 10091 | 10000 | 170.23 | 167.48 | ×1.0 | 0.25 → 0.26 | 2.95 → 3.08 |
| Sposta 10000 linee su 10.000 | sì | 10640 | 10000 | 246.09 | 212.34 | ×1.2 | 0.29 → 0.33 | 3.46 → 3.38 |
| Sposta 160 linee, progetto vuoto | sì | 164 | 160 | 2.53 | 2.58 | ×1.0 | 0.00 → 0.00 | 0.14 → 0.19 |
| Sposta 640 linee, progetto vuoto | sì | 644 | 640 | 7.55 | 8.06 | ×0.9 | 0.01 → 0.01 | 0.24 → 0.34 |
| Sposta 1 polilinee su 1.000 | sì | 1640 | 1 | 47.60 | 38.36 | ×1.2 | 0.05 → 0.05 | 0.34 → 0.32 |
| Sposta 100 polilinee su 1.000 | sì | 1640 | 100 | 48.43 | 41.15 | ×1.2 | 0.05 → 0.06 | 0.39 → 0.39 |
| Sposta 1000 polilinee su 1.000 | sì | 1640 | 1000 | 54.22 | 42.11 | ×1.3 | 0.07 → 0.07 | 0.57 → 0.51 |
| Sposta 1 muro | no | 640 | 1 | 32.21 | 26.77 | ×1.2 | 0.01 → 0.01 | 2.82 → 2.88 |
| Sposta i muri del piano terra | no | 640 | 13 | 32.60 | 27.76 | ×1.2 | 0.02 → 0.02 | 2.92 → 3.03 |
| Sposta 1 muro | sì | 640 | 1 | 33.52 | 27.21 | ×1.2 | 0.01 → 0.01 | 2.88 → 2.98 |
| Sposta i muri del piano terra | sì | 640 | 13 | 34.58 | 26.71 | ×1.3 | 0.02 → 0.02 | 3.01 → 2.92 |
| Muri semplici: 1 muro | no | 18 | 1 | 2.81 | 2.78 | ×1.0 | 0.00 → 0.00 | 0.26 → 0.28 |
| Muri semplici: tutti | no | 18 | 14 | 2.53 | 3.39 | ×0.7 | 0.00 → 0.00 | 0.27 → 0.36 |
| Muri multistrato: 1 muro | no | 109 | 1 | 4.87 | 4.49 | ×1.1 | 0.00 → 0.00 | 0.30 → 0.32 |
| Muri multistrato: tutti | no | 109 | 5 | 4.69 | 4.36 | ×1.1 | 0.00 → 0.00 | 0.32 → 0.37 |
| Muri con porte e finestre | no | 640 | 35 | 31.49 | 28.72 | ×1.1 | 0.01 → 0.02 | 2.89 → 3.16 |
| Muro con giunzione (il vicino segue) | no | 640 | 1 | 31.46 | 25.86 | ×1.2 | 0.01 → 0.01 | 2.85 → 2.90 |
| Solai e coperture | no | 640 | 8 | 29.86 | 24.58 | ×1.2 | 0.01 → 0.01 | 0.44 → 0.43 |
| Gruppo misto BIM | no | 640 | 130 | 33.79 | 28.58 | ×1.2 | 0.02 → 0.02 | 3.02 → 3.08 |
| Ruota il gruppo misto BIM | no | 640 | 130 | 35.43 | 5.37 | ×6.6 | 0.02 → 0.02 | 2.96 → 2.47 |
| Progetto grande (24 copie): 1 muro | no | 3760 | 1 | 10674.16 | 11979.64 | ×0.9 | 0.42 → 0.47 | 46.05 → 55.55 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | no | 3760 | 3250 | 10422.71 | 10867.84 | ×1.0 | 0.53 → 0.58 | 51.10 → 51.60 |
| Muri semplici: 1 muro | sì | 18 | 1 | 3.14 | 3.00 | ×1.0 | 0.00 → 0.00 | 0.29 → 0.28 |
| Muri semplici: tutti | sì | 18 | 14 | 2.67 | 3.10 | ×0.9 | 0.00 → 0.00 | 0.27 → 0.32 |
| Muri multistrato: 1 muro | sì | 109 | 1 | 5.07 | 4.87 | ×1.0 | 0.00 → 0.00 | 0.29 → 0.33 |
| Muri multistrato: tutti | sì | 109 | 5 | 4.78 | 4.34 | ×1.1 | 0.00 → 0.00 | 0.31 → 0.34 |
| Muri con porte e finestre | sì | 640 | 35 | 33.33 | 32.02 | ×1.0 | 0.02 → 0.02 | 2.97 → 3.29 |
| Muro con giunzione (il vicino segue) | sì | 640 | 1 | 33.81 | 28.98 | ×1.2 | 0.01 → 0.01 | 2.98 → 3.04 |
| Solai e coperture | sì | 640 | 8 | 32.39 | 24.57 | ×1.3 | 0.01 → 0.01 | 0.48 → 0.45 |
| Gruppo misto BIM | sì | 640 | 130 | 33.94 | 27.91 | ×1.2 | 0.02 → 0.02 | 2.98 → 2.98 |
| Ruota il gruppo misto BIM | sì | 640 | 130 | 37.90 | 4.30 | ×8.8 | 0.02 → 0.02 | 3.04 → 1.71 |
| Progetto grande (24 copie): 1 muro | sì | 3760 | 1 | 10500.52 | 11535.94 | ×0.9 | 0.40 → 0.46 | 46.73 → 58.79 |
| Progetto grande (24 copie): gruppo misto di tutto il piano | sì | 3760 | 3250 | 10741.48 | 10451.19 | ×1.0 | 0.55 → 0.63 | 51.59 → 50.15 |
| Sposta 640 linee, progetto vuoto, mouse fermo | no | 644 | 640 | 8.75 | 1.73 | ×5.0 | 0.01 → 0.01 | 0.28 → 0.30 |
| Muri con porte e finestre, mouse fermo | no | 640 | 35 | 34.88 | 3.14 | ×11.1 | 0.02 → 0.01 | 2.94 → 1.57 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | no | 10640 | 10035 | 246.40 | 14.79 | ×16.7 | 0.33 → 0.24 | 5.11 → 2.73 |
| Sposta 640 linee, progetto vuoto, mouse fermo | sì | 644 | 640 | 8.23 | 1.28 | ×6.4 | 0.01 → 0.01 | 0.26 → 0.23 |
| Muri con porte e finestre, mouse fermo | sì | 640 | 35 | 33.06 | 3.44 | ×9.6 | 0.02 → 0.01 | 2.86 → 1.56 |
| Casa + 10.000 linee, linee e muri selezionati, mouse fermo | sì | 10640 | 10035 | 244.97 | 15.32 | ×16.0 | 0.31 → 0.23 | 5.02 → 2.58 |
| Pan (tasto centrale) | sì | 10640 | 0 | 4.36 | 2.75 | ×1.6 | 0.00 → 0.00 | 0.32 → 0.29 |
| Zoom (rotellina) | sì | 10640 | 0 | 4.03 | 2.44 | ×1.7 | 0.00 → 0.00 | 0.31 → 0.30 |
| Selezione a finestra | sì | 10640 | 438 | 5.78 | 4.75 | ×1.2 | 0.00 → 0.00 | 0.30 → 0.33 |
