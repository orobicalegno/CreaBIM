# Analisi 2: selezioni grandi, colonna di destra, meccanismi comuni (30/11/2026)

Versione analizzata: **3d42c70** (anteprima con la diagnostica, eseguibile
compilato da 0cefef1, stesso codice). Nessuna modifica al programma: le
misure in più sono state fatte **solo in una copia isolata**
([prove/cronometri-e-banchi-solo-copia-isolata-2.diff](prove/cronometri-e-banchi-solo-copia-isolata-2.diff)).

## Materiale conservato

| File | Cosa contiene |
|---|---|
| [rapporti-utente/](rapporti-utente/) | I 4 rapporti dell'utente (Windows 11, i7-13620H, Intel UHD, 4K 60 Hz, scala 1,5): 160 e 640 linee, OSNAP spento e acceso. Nessun dato personale |
| [misure-grezze/4-scalabilita-sposta-4k-sezioni.txt](misure-grezze/4-scalabilita-sposta-4k-sezioni.txt) | Banchi di Sposta a 3840×2160 scala 1,5, da 1 a 10.000 linee (anche 160, 640, 5.000), muri; con la mediana di ogni sezione e dei cronometri di `planview::show` |
| [misure-grezze/5-colonna-destra-4k.txt](misure-grezze/5-colonna-destra-4k.txt) | Gli stessi casi con la colonna di destra (schede, intestazione, contenuto) misurata a parte |
| [prove/verifica-c2-mouse-fermo.rs](prove/verifica-c2-mouse-fermo.rs) | La prova che col mouse fermo ogni fotogramma cambia il modello e ne chiede un altro |
| [prove/analisi-rapporti/](prove/analisi-rapporti/) | Gli script che dividono i rapporti per fase (`python3 … rapporti-utente/*.txt`) |

Macchina dei banchi: macchina virtuale a 4 thread, senza GPU, build `fast`.
I tempi assoluti non si confrontano con il PC dell'utente; le proporzioni sì.

## Correzioni alla diagnostica (errori miei)

1. **"Pannello proprietà [frame: properties on]" era un'etichetta sbagliata.**
   `frame: properties on` (`app.rs`, `frame_body`) è un cronometro che parte
   dove inizia la colonna di destra e finisce **alla fine del fotogramma**:
   comprende le viste. `frame: areas on` parte dove iniziano le viste. La
   **differenza** fra i due è la colonna di destra; `properties` è solo il
   contenuto della scheda.
2. **C-5 ("il pannello delle proprietà costa ~4 ms") va riscritta:** il
   contenuto costa 0,05–0,14 ms; quello che costa è l'**intestazione** (punto
   B-2 sotto), e cresce con la selezione.
3. **Gli FPS del rapporto mescolano le fasi.** Sono 1000 / mediana degli
   intervalli di *tutti* i fotogrammi d'interazione (selezione, Sposta,
   dopo). Dentro una sola fase coincide con la frequenza reale; mescolando
   no:

   | Rapporto | FPS nel rapporto | FPS reali del trascinamento | Latenza interna nel trascinamento (mediana / p95) |
   |---|---|---|---|
   | 160 linee, OSNAP spento | 60,1 | 60,1 | 8,2 / 12,6 ms |
   | 160 linee, OSNAP acceso | 60,1 | 60,1 | 9,4 / 12,9 ms |
   | 640 linee, OSNAP acceso | **36,6** | **16,1** | 60,3 / 64,1 ms |
   | 640 linee, OSNAP spento | 21,3 | 20,6 | 46,6 / 51,2 ms |

4. "Snap attivi" è il tasto **OSNAP**; progetto, selezione, comando e OSNAP
   sono letti **alla fine** della registrazione.
5. I fotogrammi ogni ~490 ms senza input prima di Sposta li chiede il
   pannello della diagnostica stessa mentre registra.

## Cause accertate

Notazione: **N** elementi del progetto, **S** selezionati, **I** oggetti
disegnati nella vista, **P** punti e segmenti di snap, **r** riferimenti di
un elemento (1–4).

### B-1. Esclusione degli snap: O(S·N), con un'allocazione per coppia

`Modal::snap_exclude` (`crates/creabim-app/src/modal.rs:914`), a **ogni
fotogramma** di Sposta (anche in copia), Ruota, Specchia, Offset e del
trascinamento di una maniglia (non di Scala), per ogni elemento selezionato
chiama `Model::dependents` (`crates/creabim-core/src/model.rs:142`), che
scorre **tutto** il modello e per ogni elemento costruisce un vettore nuovo
dei suoi riferimenti (`Element::references`, `element.rs:76`). Con 640 linee
in un progetto di 731: 640 × 731 ≈ 470.000 vettori creati e buttati a ogni
fotogramma. Il risultato non cambia mai durante il comando: gli snap sono
già congelati (`freezes_snaps`).

Misure (banchi, schermo 4K): selezione = progetto: 160 → 0,55 ms; 640 →
9,9; 1.000 → 14,4; 5.000 → 352; 10.000 → 1.732 ms. Su un progetto fisso di
10.640 elementi cresce con S: 1 → 0,7; 100 → 16; 640 → 103; 10.000 → 1.750
ms (circa 15 ns per coppia). Utente: 160 → 0,9 ms; 640 → 12,8–13,2 ms.

Si calcola **anche con OSNAP spento**: il blocco in `planview.rs` (dove c'è
`Perf::new("snap exclusion")`) non guarda lo stato di OSNAP.

### B-2. Intestazione delle proprietà: altri O(S·N) e calcoli geometrici a ogni fotogramma

- Il pulsante **Elimina** (`actionbar.rs:309`) calcola per il suggerimento
  "Elimina e i N collegati" `dependents` di ogni selezionato, **a ogni
  fotogramma**: stesso costo di B-1 (640 su 10.000: 99 ms; 10.000: 1,65–1,8
  s). È la colonna di destra da 14 ms nei rapporti con 640 linee.
- **Aggancia in alto** dei muri (`actionbar.rs`, `own_actions` →
  `creabim_core::walls::attach_candidates`, `walls.rs:413`): per ogni muro
  selezionato ricalcola le facce inferiori di **tutti** tetti, solai e
  controsoffitti, solo per abilitare il pulsante. 13 muri: 14,4 ms per
  fotogramma (1 muro: 1,4 ms).
- `mark_warning` (`marksui.rs:66`) scorre tutte le sigle del progetto a ogni
  fotogramma (`marks::duplicates`): O(N), piccolo oggi.

### B-3. Selezione e snap nascosti cercati in liste: O(I·S) e O(P·S)

- `Selection::contains` (`selection.rs:44`) scorre la lista dei selezionati.
  Il disegno della pianta lo chiama per ogni oggetto disegnato
  (`planview.rs`, ciclo di `draw_item`), poi maniglie, marcatori, riferimenti:
  tratto 1669–1908 di `planview::show` = 5 ms con 1 selezionato su 10.000,
  20 ms con 640, 95 ms con 10.000. **Nell'analisi 1 l'avevo esclusa**, ma
  solo al caso 1.000 su 10.000, dove dominava B-1: con selezioni più grandi
  pesa.
- `Snapper::hidden` (`snaps.rs:751`) scorre la lista degli esclusi per ogni
  punto e segmento di snap: con OSNAP acceso è O(P·S). Utente: 160 → 0,65
  ms, 640 → 7,75 ms (×12 per ×4). Con OSNAP spento il filtro si ferma prima.

### B-4. Lavoro fatto a ogni fotogramma per un pulsante che forse non si preme

`planview.rs` (tratto 1246–1397): per "inquadra la selezione" costruisce
**a ogni fotogramma** una copia di tutti gli oggetti disegnati selezionati
(con `Selection::contains` per ogni oggetto) e la loro estensione. 10.000
selezionati: 37 ms; 640 su 10.000: 4 ms.

### B-5. Ciclo continuo col mouse fermo (C-2, confermata)

`Modal::apply` (`modal.rs:1387`, `:1559`) annulla e riapplica la modifica
provvisoria a ogni fotogramma anche se lo spostamento è identico; ogni
revisione nuova chiede un fotogramma. Prova isolata: 60 fotogrammi senza
input → 60 modifiche e 60 richieste, con OSNAP spento e acceso.

### B-6. Pianta ricostruita per intero a ogni fotogramma (C-1)

`drawing_live` (`app.rs`, "drawing_live: build here") ricostruisce l'intera
pianta della vista a ogni revisione. Non dipende dalla selezione ma dal
progetto: **150–195 ms con 10.640 elementi anche spostando 1 linea**; 18–19
ms nella casa di esempio spostando muri. Dentro, `creabim-geom/src/plan.rs`
(righe ~1107 e ~1130) chiama `Model::dependents` **per ogni muro** per
trovarne porte e finestre: O(muri·N) a ogni ricostruzione. Lo stesso nella
scena 3D (`creabim-geom/src/scene.rs:98`, `:1009`) e in `transform.rs` (la
modifica provvisoria stessa).

### B-7. Presentazione

Invariata rispetto all'analisi dei primi rapporti: VSync, 2 fotogrammi in
coda (`egui_wgpu::SurfaceConfig::HIGH_THROUGHPUT`), Vulkan in finestra.
Con 160 linee Volumen lavora 8–9 ms e aspetta lo schermo; con 640 lavora
46–60 ms e lo schermo non è più il limite.

## Dove vanno i tempi, caso utente 640 linee

| Sezione (mediana nel trascinamento) | OSNAP spento | OSNAP acceso | Causa |
|---|---|---|---|
| Esclusione degli snap | 13,2 ms | 12,8 ms | B-1 |
| Colonna di destra (properties on − areas on) | 14,0 ms | 14,2 ms | B-2 (Elimina) |
| Ricerca snap vicino al cursore | 1,2 ms | 7,8 ms | B-3 (Snapper) |
| Resto di `planview::show` (disegno, maniglie, inquadra) | ~6,9 ms | ~14,4 ms | B-3, B-4 |
| Pianta ricostruita | 4,2 ms | 3,9 ms | B-6 |
| Modifica provvisoria | 1,3 ms | 1,3 ms | (B-6, transform) |
| Pannelli web + colonna sinistra | 4,5 ms | 4,6 ms | da analizzare |
| **Fotogramma (interfaccia)** | **44,1 ms** | **57,7 ms** | |

## Piano incrementale (nessun intervento ancora autorizzato)

Ordine: prima ciò che dà più beneficio con meno rischio. Ogni intervento:
commit separato; misure prima e dopo con gli stessi banchi sulla stessa
macchina e una registrazione dell'utente; test che falliscono senza la
correzione; CI e anteprima verificate. Nessuna riduzione della qualità
grafica, nessuna funzione tolta.

### P-0. Misure affidabili (diagnostica e banchi)

- **Cosa:** etichetta corretta ("colonna di destra" = properties on − areas
  on); FPS e statistiche **per fase** (fuori comando, avvio, trascinamento
  col mouse in movimento, mouse fermo, conclusione) con FPS reali =
  fotogrammi/durata; fase del comando e OSNAP **per fotogramma**; fotogrammi
  chiesti dal pannello esclusi. Banchi: dimensioni 160, 640, 5.000;
  colonna di destra misurata; **gruppo misto BIM** (muri stratificati con
  porte e finestre, solai, tetto, travi, pilastri, retini); Copia/Ruota/Scala
  sui muri; 3D.
- **Codice:** `diag.rs`, `diagui.rs`, `bench_tests.rs` (nessun cambiamento
  al comportamento del programma).
- **Rischio:** basso. **Test:** quelli esistenti di `diag`, più uno per fase.

### P-1. Indice comune dei riferimenti inversi (B-1, B-2, B-6)

- **Cosa:** il modello tiene, aggiornato a ogni inserimento, sostituzione e
  rimozione, l'elenco di chi riferisce ogni elemento; `dependents(id)`
  diventa una lettura, e si aggiunge `dependents_of(&[id])` per un insieme.
  Poi: esclusione degli snap calcolata **una volta** all'inizio della fase di
  inseguimento e conservata fino a fine comando (o a un cambio di selezione
  o di modo); suggerimento di Elimina calcolato con l'indice.
- **Codice:** `creabim-core/src/model.rs` (insert/replace/remove, clone,
  caricamento), `modal.rs` (`snap_exclude`), `actionbar.rs`.
- **Complessità:** `dependents` da O(N·r) a O(dipendenti); esclusione da
  O(S·N·r) per fotogramma a O(S) una volta per comando; suggerimento di
  Elimina da O(S·N·r) a O(S) per fotogramma.
- **Beneficio atteso:** utente 640 linee: −13 ms (esclusione) −14 ms
  (colonna destra) per fotogramma; 10.000 selezionati: −3,4 s per
  fotogramma. Inoltre ogni ricostruzione della pianta e della scena 3D, la
  modifica provvisoria (`transform.rs`), le giunzioni (`joins.rs`), la
  cancellazione (`ops.rs`), gli abachi e l'IFC smettono di scorrere il
  modello per ogni muro.
- **Beneficiano direttamente:** Sposta, Copia, Duplica, Ruota, Specchia,
  Offset, trascinamento delle maniglie (esclusione degli snap); tutti i
  comandi con una selezione (suggerimento di Elimina); Elimina, Isola; costruzione di
  piante, sezioni e 3D. **Indirettamente:** tutti gli oggetti (muri con le
  loro porte e finestre, solai, tetti, travi, pilastri, retini, quote ed
  etichette collegate, viste e livelli).
- **Dipendenze BIM da preservare:** aperture → muro ospite, etichette e
  quote → elemento e vista, viste di pianta → livello, viewport → foglio e
  vista, crop box → vista; muri e solai → livello. L'insieme restituito deve
  essere identico a oggi (l'ordine è da mantenere deterministico).
- **Rischi:** indice non aggiornato in qualche percorso (annulla/ripeti,
  caricamento di file vecchi, unione di modelli, copie per i lavori in
  sottofondo). **Test:** dopo ogni transazione, annulla, ripeti e
  caricamento, indice uguale a quello ricalcolato da zero (controllo attivo
  in tutti i test); equivalenza `dependents` nuovo/vecchio su casa di
  esempio, starter, progetti con quote, etichette, porte e finestre; snap
  mai sugli elementi in movimento né sui loro dipendenti; Esc e Annulla
  invariati. **Misure:** `bench_move_2d_lines`, `bench_move_bim`, gruppo
  misto, colonna di destra; registrazione utente 640 linee e casa con muri.

### P-2. Ricerche a costo costante: selezione e snap nascosti (B-3)

- **Cosa:** `Selection` tiene accanto alla lista (che conserva l'ordine e
  l'elemento attivo) un insieme per `contains`; `Snapper` tiene gli esclusi
  in un insieme.
- **Codice:** `selection.rs`, `snaps.rs` (`hide`, `hidden`).
- **Complessità:** disegno da O(I·S) a O(I); ricerca snap da O(P·S) a O(P).
- **Beneficio:** utente 640 con OSNAP: −7 ms; 10.000 selezionati: −95 ms
  di disegno, ricerca snap da 48–188 ms a pochi ms.
- **Beneficiano:** ogni vista 2D (piante, sezioni, prospetti) e ogni
  oggetto disegnato; selezione a finestra, maniglie, evidenziazione; snap in
  tutti i comandi.
- **Rischi:** bassi; l'ordine della selezione (attivo per ultimo) va
  mantenuto. **Test:** quelli di `Selection` (aggiungi, togli, Shift, retain,
  ordine di `all()`), equivalenza casuale con la lista; snap esistenti.

### P-3. Niente lavoro col mouse fermo (B-5)

- **Cosa:** la modifica provvisoria si riapplica solo se cambia qualcosa che
  la determina (trasformazione, copia sì/no, facce/elementi, valori
  digitati, ortho); senza cambiamenti nessuna revisione nuova, nessun
  fotogramma chiesto.
- **Codice:** `modal.rs` (`apply`, `step_inner`, `step_relative`),
  `handles.rs` (trascinamento maniglie).
- **Complessità:** fotogramma col mouse fermo da O(modifica + pianta + 3D)
  a nessun fotogramma.
- **Beneficio:** CPU e GPU a riposo (sul portatile più margine termico per
  la CPU), coda dei fotogrammi vuota alla ripresa del movimento.
- **Beneficiano:** tutti i comandi di modifica in 2D e 3D, tutti gli oggetti.
- **Rischi:** basso-medio: un cambiamento di stato non considerato
  lascerebbe l'anteprima ferma. **Test:** la prova isolata diventa
  permanente (fotogrammi senza input: revisione invariata, nessuna
  richiesta); digitazione di lunghezza e angolo, Shift, F, Ctrl per la
  copia aggiornano l'anteprima; Esc e Annulla (aree delicate) invariati.

### P-4. Calcoli della colonna di destra solo quando servono (B-2, B-4)

- **Cosa:** lo stato dei pulsanti che richiede geometria (Aggancia in alto)
  si calcola quando cambiano selezione o modello e **non durante un
  comando in corso** (resta quello di prima); "inquadra la selezione"
  calcola l'estensione al clic; il controllo delle sigle doppie si ricorda
  per revisione.
- **Codice:** `actionbar.rs`, `planview.rs` (pulsanti di navigazione),
  `marksui.rs`.
- **Complessità:** Aggancia: da O(muri sel. · tetti/solai · geometria) per
  fotogramma a una volta per cambio; inquadra: da O(I·S + copia) per
  fotogramma a O(I) al clic.
- **Beneficio:** 13 muri: −14 ms per fotogramma; grandi selezioni −4…37 ms.
- **Beneficiano:** muri (anche stratificati), tetti, solai, controsoffitti;
  ogni selezione.
- **Rischi:** pulsante abilitato in modo sbagliato se la cache non si
  invalida. **Test:** muro sotto un tetto / non sotto → stato del pulsante
  identico a oggi prima e dopo una modifica e un annulla; "inquadra" porta
  alla stessa vista.

### P-5. OSNAP spento: niente ricerca degli snap

- **Cosa:** con OSNAP spento non si scorrono punti e segmenti; l'esclusione
  (già calcolata una volta con P-1) si prepara solo se OSNAP viene acceso
  durante il comando.
- **Rischio:** medio-basso. **Test:** con OSNAP spento il punto usato è
  identico a oggi in tutti i comandi (Sposta, Copia, Ruota, Scala, disegno
  di muri e linee), anche con ORTHO, POLAR e passo di griglia; acceso a metà
  comando funziona. **Beneficio:** 1–48 ms secondo i casi.

### P-6. Presentazione

Coda a 1 fotogramma come impostazione; prova DirectX 12 (`WGPU_BACKEND=dx12`)
e Mailbox se disponibili; misure con PresentMon e video al rallentatore
(vedi analisi dei primi rapporti). Vale per tutto il programma.

### P-7. Anteprima dello spostamento separata dalla ricostruzione (B-6)

È l'intervento che rende veloce anche il caso "1 linea in un progetto
grande" (150–195 ms oggi) e i muri (18 ms nella casa di esempio, molto di
più in un progetto vero). Va fatto **dopo** P-1…P-5, a passi.

- **Cosa (meccanismo comune):** durante il trascinamento la pianta degli
  elementi fermi resta quella costruita prima; gli oggetti che si muovono
  **rigidamente** (la selezione e ciò che la segue senza deformarsi: porte e
  finestre nei muri spostati, etichette) sono disegnati trasformati; gli
  oggetti che **si deformano** (muri collegati che si allungano, giunzioni e
  risvolti delle stratigrafie, quote associate, locali, solai e tetti tagliati
  dai muri) sono ricalcolati esatti in sottofondo con il meccanismo dei
  lavori già esistente (`builds.rs`) e sostituiscono l'anteprima appena
  pronti. Al clic la modifica vera si fa una volta, con il codice di oggi.
- **Passi:** (a) pianta, Sposta e Copia; (b) Ruota, Scala, Specchia; (c)
  maniglie; (d) 3D, con una trasformazione per gli oggetti in movimento
  invece di ricostruire e ricaricare la scena.
- **Oggetti che richiedono interventi specifici:** muri con giunzioni
  (`joins::follow`), stratigrafie e giunti tra facce uguali (`flush.rs`),
  solai e tetti tagliati dai muri (`apply_joins`), quote associate, locali,
  retini legati ai contorni, scale, facciate continue.
- **Rischi:** medio-alti (anteprima diversa per qualche fotogramma dal
  risultato, che resta sempre esatto). **Test:** equivalenza del modello
  finale e della cronologia con il percorso di oggi per ogni tipo di
  oggetto e per i gruppi misti; Esc e Annulla; immagini dei test visivi
  invariate (nessun aggiornamento senza approvazione).

### Dopo

Pannelli web e colonna sinistra (2–5 ms a ogni fotogramma), testo durante
lo zoom (O-8), 3D ridisegnato senza cambiamenti (O-9), ricostruzioni
parziali della pianta (O-5).

## Stima per il caso dell'utente (640 linee, trascinamento)

Stima, da verificare con le misure: P-1 + P-2 + P-4 tolgono circa 27 ms
(OSNAP spento) e 34 ms (acceso): da 44–58 ms a circa 17–24 ms per
fotogramma. Per scendere stabilmente sotto i 16 ms anche nei progetti
grandi serve P-7.
