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
