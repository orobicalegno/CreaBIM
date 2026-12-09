# P-7 fase B-S: Snap fermi e mobili, pianta e 3D (5 dicembre 2026)

Autorizzazione dell'utente (5/12): "Autorizzo la fase B-S – Ottimizzazione
degli Snap 2D e 3D. Procedi secondo il piano già concordato" (sezione
3.6 di [p7-piano.md](p7-piano.md)), con la correzione di DF-4.

Tutto ciò che segue è verificato **nel banco senza interfaccia** (pianta
disegnata da egui senza finestra, eventi del mouse simulati; la vista 3D
non si può disegnare nel banco: i suoi Snap sono raccolti come fa il
programma, dalla scena 3D del modello mostrato). **Non verificato:** la
vista 3D vera (GPU, comandi e maniglie dentro la vista 3D, spingi/tira),
il PC dell'utente.

## 1. Che cosa cambia

Prima:
- in pianta, durante un comando che segue il cursore (Sposta, Ruota,
  Scala, Specchia, Offset, copie con Ctrl) o il trascinamento di una
  maniglia, gli Snap restavano quelli raccolti all'inizio, senza gli
  elementi spostati e quelli che vi fanno riferimento. I **muri che
  seguono** (che si allungano o accorciano per restare collegati) e i
  vicini ritagliati con loro restavano agganciabili **dove erano prima**
  (DF-4), e non dove sono;
- nella vista 3D accanto, durante un comando in pianta, tutti gli Snap
  3D venivano **raccolti di nuovo a ogni movimento**: corretti ma
  costosi (centinaia di millisecondi in BIM 8).

Ora, in pianta e in 3D:
- **Snap fermi**: quelli raccolti all'inizio restano (non si rifanno
  durante il comando);
- **Snap mobili**: gli elementi **cambiati nel modello** rispetto al
  progetto confermato — i muri che seguono (che si allungano o
  accorciano per restare collegati) e ciò che vi fa riferimento, come
  le porte e le finestre in essi — se il loro disegno (in pianta) o la
  loro forma (in 3D) è diversa da quando gli Snap sono stati raccolti,
  perdono gli Snap fermi e sono presi dal disegno o dalla scena
  **mostrati in quel momento**, con i loro incroci con il resto;
- di questi restano agganciabili **solo i punti e i bordi che non si
  sono mossi** (per esempio l'estremo lontano del muro che segue). Ciò
  che si muove con il cursore (l'estremo del muro che segue, le copie
  di Offset, la faccia trascinata da una maniglia) è **escluso**: un
  marcatore lì inseguirebbe il cursore e il punto preso sarebbe diverso
  da quello mostrato. È la regola D6 ("esclusi correttamente dove le
  regole del comando non li consentono"), e **mai** nella posizione
  iniziale (DF-4);
- gli elementi che cambiano **solo nel disegno**, senza cambiare nel
  modello (un muro ritagliato da quello che gli si sposta sopra, una
  stanza), restano agganciabili come all'inizio, cioè come prima di
  B-S: così il marcatore su quel muro non sparisce e non salta da un
  fotogramma all'altro (D1);
- ciò che si sta spostando resta escluso, come prima;
- alla conferma (clic, Invio, rilascio della maniglia), con Esc, Annulla
  e Ripeti: gli Snap si raccolgono una volta, come prima;
- F3 (OSNAP) come prima: spento, nessuno Snap 3D raccolto (P-5); riacceso,
  subito quelli di ciò che è mostrato.

Il confronto "che cosa è cambiato" si fa sul contenuto vero: nel modello
elemento per elemento, nel disegno sui punti, estremi, centri e testi.
Non dipende dal tipo di comando né dal tipo di elemento (linee, muri
multistrato, aperture, gruppi misti, riferimenti).

Quando l'anteprima non è fuori dal progetto (anteprima classica di B-1,
o un comando che scrive un passo all'inizio, come Duplica) gli Snap
restano quelli raccolti all'inizio, esattamente come prima di B-S.

Non cambia: il tipo di Snap e le loro priorità, le modalità attive, il
punto acquisito al clic (lo stesso calcolo del marcatore mostrato: DF-1),
i comandi, Annulla e Ripeti, il salvataggio.

Un caso resta come prima, di proposito: se nella vista 3D è mostrato un
riferimento che riproduce un'altra vista (le sue linee cambiano con il
modello), gli Snap 3D durante un comando in pianta si raccolgono ancora
di nuovo a ogni movimento.

## 2. Test

| Test | Che cosa verifica | Piano |
|---|---|---|
| `df4_no_snap_is_left_where_the_walls_that_follow_were` | Sposta di un muro della casa: nessuno Snap dove gli angoli del muro collegato erano prima; nessun marcatore lì portandoci il cursore; gli Snap in uso sono quelli attesi; dopo Esc, quelli del progetto | DF-4, D6, S2 |
| `while_following_the_snaps_are_those_of_what_is_shown` | Sposta, Ruota, Scala, Specchia, Offset su muro della casa, muro multistrato, gruppo misto (muri, porte, finestre, linee), linea: a ogni fotogramma (in movimento e a cursore fermo) gli Snap della pianta (e della vista 3D per Sposta e Ruota) sono **esattamente** quelli raccolti da zero (vedi sotto); poi dopo la conferma, Annulla, Ripeti, oppure Esc | S2, S3, R1, R2 |
| `a_grip_drag_and_ctrl_copies_snap_to_what_is_shown` | lo stesso per il trascinamento di una maniglia di muro (i muri collegati seguono) e per le copie con Ctrl durante Sposta | S2, S3 |
| `while_following_the_snaps_are_not_gathered_again_whole` | durante il comando nessuna raccolta completa, né in pianta né in 3D; dopo la conferma, una | richiesta "nessuna ricostruzione completa" |
| `f3_during_move_with_the_3d_view` | F3 durante Sposta con la vista 3D: spento nessuno Snap; riacceso, quelli di ciò che è mostrato | S4 |
| `in_a_larger_project_the_plan_snaps_are_those_of_what_is_shown` | BIM 2 copie: Sposta di un muro e del gruppo misto | S3, progetti grandi |
| `snaps_brought_up_to_date_hold_what_snaps_gathered_afresh_hold` (`snaps.rs`) | poligoni, linee, archi, testi, guide; elementi nascosti; un elemento cambiato solo nel disegno; ritorno alla posizione iniziale | S3 |
| `snaps_3d_brought_up_to_date_hold_what_snaps_gathered_afresh_hold` (`snaps.rs`) | scena 3D della casa, un elemento spostato e uno tolto | S3 in 3D |
| `move_takes_each_point_as_the_button_goes_down` (DF-1) e `a_sliding_grip_stops_on_an_edge_across_its_path` | marcatore mostrato = punto preso, anche portando un muro sull'estremo di un altro | D1 |
| tutti i test esistenti (DF-1, R1-R7, E1-E2, P-5, snap) | passano, nessuno cambiato | R4, R7 |

"Raccolti da zero" vuol dire: gli Snap di tutto il disegno come era
all'inizio, salvo gli elementi cambiati nel modello presi dal disegno
mostrato, raccolti di nuovo dal programma senza scorciatoie; di questi
si tengono quelli presenti anche all'inizio (cioè non mossi).

"Esattamente" vuol dire: gli stessi punti (con il loro tipo) e gli
stessi bordi, al micrometro, senza uno in più né in meno.

**Prove inverse** (tolta di proposito una parte, i test se ne accorgono;
rifatte sulla versione finale):
- nessun elemento considerato cambiato (cioè gli Snap com'erano prima di
  B-S): fallisce il test DF-4 ("a snap is left where the joined wall was
  drawn");
- ogni elemento disegnato diversamente considerato cambiato, anche solo
  ritagliato (la prima versione): falliscono il test DF-1 e quello della
  maniglia che si ferma su un bordo (marcatore e punto preso diversi);
- senza gli Snap mobili in 3D: falliscono F3 e il test dei cinque
  comandi;
- senza gli incroci tra Snap mobili e fermi: falliscono quattro test su
  sei;
- con gli Snap 3D raccolti di nuovo a ogni movimento (com'era prima):
  fallisce il conteggio.

**Trovati e corretti durante il lavoro** (nel codice nuovo, prima del
commit, intercettati dai test):
- un controllo usava l'elenco degli elementi cambiati del fotogramma
  precedente (incroci in più vicino ai muri che seguono);
- il riconoscimento "disegno cambiato" usava una firma troppo debole;
- la prima versione rendeva agganciabile anche ciò che si muove con il
  cursore (le copie di Offset, la faccia della maniglia, l'estremo del
  muro che segue): sei test esistenti (DF-1, Offset, anteprima classica,
  maniglia, cursore fuori dalla pianta) fallivano. Corretto con la
  regola D6 sopra;
- considerare "cambiato" anche un muro solo ritagliato faceva sparire e
  ricomparire il suo marcatore fra un fotogramma e l'altro (il disegno
  della pianta arriva un fotogramma dopo: OS-2), e il punto preso non
  era quello mostrato (test DF-1). Corretto: conta il modello.

## 3. Misure

Profilo `fast`, contenitore a 4 core virtuali, OSNAP acceso. Prima e
dopo **nello stesso programma, a turni** (prima, dopo, prima, dopo): fra
due esecuzioni separate la velocità della macchina cambiava più di B-S
(il disegno della pianta, che B-S non tocca, andava da 434 a 527 ms in
BIM 8). "Prima" è il comportamento di prima di B-S, rimesso nei test da
`snaps::TEST_CLASSIC_SNAPS`; una misura separata sul codice di prima
(commit 371ab7f) dà gli stessi ordini di grandezza.

Il banco con la vista 3D ora aggiorna a ogni fotogramma la scena 3D
mostrata, come fa il programma (fuori dal tempo misurato), e lascia fuori
dagli Snap 3D ciò che il programma lascia fuori durante un comando:
prima teneva la scena iniziale. Per questo i numeri "con vista 3D" non
sono confrontabili con quelli di B-0 e B-1, ma prima e dopo qui sotto sì.

Uscite complete: [prove/20261205-bs-misure.txt](prove/20261205-bs-misure.txt).

Mediana del tempo per fotogramma durante il comando (giro 1 / giro 2),
versione finale:

| Scenario | Elementi | Prima di B-S | Con B-S |
|---|---|---|---|
| BIM 8 copie: 1 muro, **con vista 3D accanto** | 1.680 | 822 / 836 ms | 484 / 476 ms |
| BIM 8 copie: 1 linea, **con vista 3D accanto** | 1.681 | 781 / 848 ms | 451 / 470 ms |
| Specchia 1 muro (casa), **con vista 3D** | 646 | 84 / 95 ms | 28 / 27 ms |
| Offset 1 muro (casa), **con vista 3D** | 646 | 91 / 90 ms | 24 / 27 ms |
| BIM 8 copie: 1 muro, solo pianta | 1.680 | 461 / 477 ms | 471 / 467 ms |
| BIM 8 copie: 1 linea, solo pianta | 1.681 | 448 / 484 ms | 471 / 467 ms |
| Specchia 1 muro (casa), solo pianta | 646 | 24 / 24 ms | 27 / 21 ms |
| Offset 1 muro (casa), solo pianta | 646 | 25 / 26 ms | 26 / 24 ms |
| Sposta 1 linea su 10.000, solo pianta | 10.640 | 117 / 115 ms | 117 / 116 ms |

In solo pianta le differenze sul totale sono dentro la variazione fra
giri (il disegno della pianta, che B-S non tocca, pesa quasi tutto il
fotogramma). Le parti degli Snap, misurate a parte in ogni fotogramma
(media dei due giri):

| Scenario, solo pianta | Snap prima (aggiornamento + ricerca) | Snap con B-S |
|---|---|---|
| BIM 8, 1 muro | 0,1 + 5,4 ms | 2,0 + 3,6 ms |
| BIM 8, 1 linea | 0,1 + 5,6 ms | 0,7 + 3,7 ms |
| Casa, Specchia / Offset | 0,0 + 0,6 ms | 0,5 + 0,3 ms |
| 1 linea su 10.000 | 0,1 + 2,1 ms | 1,0 + 1,4 ms |

In pianta quindi B-S costa fra −1,3 e +0,3 ms per fotogramma: è
neutro. Con la vista 3D accanto il fotogramma scende di circa 340-380 ms
in BIM 8 e di circa 60-70 ms nella casa (da ~90 a ~26 ms): non si
raccolgono più tutti gli Snap 3D a ogni movimento.

Rispetto alla versione intermedia (in cui anche gli elementi solo
ritagliati contavano come cambiati) la casa con la vista 3D scende
ancora, da ~42 a ~26 ms: c'è meno da rifare a ogni movimento. Le misure
della versione intermedia restano nel file delle prove.

Durante il lavoro una prima versione costava in pianta 3-5 ms in più
per fotogramma (confronto del disegno e doppio controllo per punto):
misurato, corretto prima del commit.

## 4. Lo scostamento di B-1 (112 → 123 ms su 1 linea tra 10.000)

Richiesta dell'utente: ricontrollare, senza aprire un nuovo fronte, lo
scostamento misurato in B-1. Tre giri a turni, nello stesso programma
(`bench_p7_b1_line_among_10000_again`):

| Giro | Anteprima classica | B-1 |
|---|---|---|
| 1 | 118 ms | 124 ms |
| 2 | 122 ms | 121 ms |
| 3 | 146 ms | 126 ms |

Sul totale per fotogramma la differenza è **dentro la variazione** fra
giri (lo stesso percorso va da 118 a 146 ms). Le parti del fotogramma
mostrano però un costo piccolo e costante di B-1: la modifica
provvisoria passa da 0,2 a 5,3 ms (la copia del progetto con la
modifica: 10.640 elementi) e la vista 2D da 11 a 15 ms. In tutto circa
9 ms per fotogramma su ~120, in questo caso estremo (un elemento fra
diecimila). Registrato; nessun intervento ora: la fase B-2 (trasformare
il disegno invece di rifarlo) toglie gran parte del lavoro di quel
fotogramma.

## 5. Ripristino indipendente

B-S è un commit a sé: annullarlo riporta gli Snap di prima senza toccare
B-1. Nei test, `snaps::TEST_CLASSIC_SNAPS` rimette il comportamento di
prima (serve alle misure); nel programma non c'è un interruttore.

## 6. Collaudo da fare sul PC dell'utente

Indispensabile (nessuna di queste cose si può provare qui):
1. **DF-4.** Pianta del piano terra, Sposta di un muro collegato ad
   altri: durante lo spostamento, nessun marcatore di Snap dove era
   l'estremo del muro collegato **prima** dello spostamento, né
   sull'estremo che si allunga con il cursore; l'estremo lontano del
   muro collegato (fermo) si aggancia come prima.
2. **Vista 3D accanto alla pianta**, OSNAP acceso, Sposta in pianta in
   un progetto medio o grande: il movimento deve essere più fluido di
   prima; nella vista 3D nessun marcatore dove i muri che seguono
   erano prima.
3. **Marcatore = punto acquisito:** in Sposta, Ruota, Copia con Ctrl,
   portare il muro spostato sull'estremo di un altro muro e cliccare sul
   marcatore: il punto preso è quello del marcatore, al primo clic; il
   marcatore non sparisce e non salta mentre il cursore è fermo.
4. **F3** durante Sposta, con pianta e 3D: spento nessun marcatore,
   riacceso subito.
5. **Esc, Ctrl+Z, Ctrl+Y, salvataggio** dopo un comando: come prima;
   Snap corretti subito dopo.
6. Maniglie in pianta e **in 3D**, spingi/tira: gli Snap durante il
   trascinamento sono dove si vedono gli elementi.
7. Muri multistrato, aperture, gruppi misti: Sposta e Ruota con gli
   Snap attivi.

Se qualcosa non va: dire in quale vista, con quale comando e su quale
elemento; il commit di B-S si può togliere da solo (sezione 5).

## 7. Esito del collaudo (5 dicembre 2026)

L'utente: "Collaudo B-S sul mio PC completato con esito positivo. Tutte
le sei verifiche sono state superate senza problemi."

L'anteprima permanente `volumen-anteprima-20261205-1907-28a92f3`
(commit 28a92f3) è il **punto di riferimento verificato dall'utente**
per i confronti delle fasi successive: va conservata, come
`volumen-anteprima-20261205-1519-e41ce8e` (B-1).
