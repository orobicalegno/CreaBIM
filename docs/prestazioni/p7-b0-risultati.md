# P-7 fase B-0: risultati (5 dicembre 2026)

Autorizzazione dell'utente (5/12): "B-0: diagnosi di DF-1 e
predisposizione dei test di riferimento. Correzione circoscritta di DF-2,
con i relativi test." Nessuna correzione oltre DF-2 è stata applicata;
il comportamento del programma non cambia, salvo il salvataggio
automatico (DF-2) e il rapporto di diagnostica (formato 6).

Tutto ciò che segue è verificato **nel banco senza interfaccia**
(egui senza finestra, solo la pianta, eventi del mouse simulati), non sul
PC dell'utente.

## 1. DF-2 corretto

Il salvataggio automatico aspetta la fine del comando: dettagli e test
in [../difetti-prioritari.md](../difetti-prioritari.md#df-2-il-salvataggio-automatico-salva-la-posizione-provvisoria-durante-un-comando).
Recupero della copia automatica provato durante il comando, dopo Esc,
dopo la conferma e dopo Annulla.

## 2. DF-1: diagnosi

Strumenti nuovi:
- **rapporto di diagnostica formato 6**: ogni pressione e rilascio, il
  punto Snap mostrato, se egui ha contato il clic, se il comando l'ha
  preso, i "secondi clic necessari"
  ([diagnostica-formati.md](diagnostica-formati.md));
- **banco dei clic** con fotogrammi lenti simulati (17, 200, 500,
  1000 ms) e sette modi di cliccare, su casa e casa + 10.000 linee.

Risultato (dettagli e proposta di correzione in
[../difetti-prioritari.md](../difetti-prioritari.md#df-1-nei-progetti-complessi-a-volte-servono-due-clic-per-acquisire-un-punto-snap)):
- gli strumenti di disegno in pianta prendono il punto alla pressione:
  nessun clic perso, punto preso = marcatore Snap (scarto 0,000001 m);
- Sposta e gli altri comandi che prendono il punto al rilascio perdono
  il clic se la mano si sposta più di 6 punti o se tra pressione e
  rilascio passano più di 0,8 s di fotogrammi; con 5 punti di movimento
  prendono il punto del rilascio, non il marcatore (0,17-0,19 m);
- quale dei due casi succede sul PC dell'utente lo dirà un rapporto di
  formato 6.

Uscita delle prove: [prove/20261205-df1-clic-e-punto-snap.txt](prove/20261205-df1-clic-e-punto-snap.txt)
e [prove/20261205-b0-prove.txt](prove/20261205-b0-prove.txt).

## 3. Test di riferimento (comportamento di oggi, fissato prima di B-1)

In `crates/creabim-app/src/p7b0_tests.rs`, modulo `riferimenti`;
passano tutti con il codice di oggi e devono passare in ogni fase di B.
Attraversano il programma intero nel banco (comando dal menu, clic e
tasti nella pianta), così restano validi qualunque cosa B-1 cambi sotto.

| Test | Che cosa fissa | Piano |
|---|---|---|
| `esc_in_every_stage_leaves_the_project_as_it_was` | Sposta, Ruota, Scala, Specchia, Offset: Esc in ogni fase lascia il progetto com'era, lo stesso elenco di annullamento, niente di non confermato | R1 |
| `each_confirmed_command_is_one_step_undone_and_redone_exactly` | gli stessi cinque comandi: un passo ciascuno, due comandi di fila due passi; Annulla e Ripeti tornano esattamente agli stati | R2 |
| `move_reads_out_the_distance_and_a_typed_length_goes_exactly_that_far` | la lettura della distanza durante Sposta è la distanza mostrata; "2m" + Invio sposta esattamente 2 m nella direzione del cursore | R3, D2 |
| `ctrl_during_move_leaves_a_copy_at_each_click` | Ctrl durante Sposta lascia una copia (muro con ciò che ospita) a ogni clic, un passo ciascuna | R3 |
| `f3_during_move_turns_the_snaps_off_and_on` | F3 a metà di Sposta: marcatore sparisce, poi torna nello stesso punto | S4 |
| `the_diagnostics_list_each_click_with_the_snap_shown` | il rapporto registra il clic di Sposta con lo Snap mostrato e "preso" | D1 |

Già coperti da test esistenti, a livello di comando: Shift e tasti
X/Y/Z (`shift_keeps_square_and_an_axis_key_keeps_to_it`), distanza
digitata nelle unità del progetto, Esc che torna al punto base, copie
con Ctrl, Specchia, Offset, Ruota (in `modal.rs`); ripetizione dei
comandi e finestre Salva/Annulla (R4, `cmdline.rs`, `osnapui.rs`); DF-2
(`df2_autosave`).

Correzione del banco (non del programma): il banco non azzerava a ogni
fotogramma il marcatore Snap, come fa il programma (`begin_marks`), e
mostrava quindi un marcatore vecchio dopo F3. Ora lo azzera. Le prove
DF-1 rilanciate dopo la correzione danno gli stessi risultati.

## 4. Scoperte nuove (registrate, non corrette)

- **DF-3** (salvataggio manuale e copia di recupero durante un comando
  scrivono la posizione provvisoria): riprodotto dalla prova
  `sonda_df3_salva_durante_sposta`.
- **DF-4** (Snap obsoleto dei muri che seguono): durante Sposta di un
  muro, l'estremo di un muro collegato che si allunga **non** è
  agganciabile nella posizione attuale, mentre nella **posizione
  iniziale**, dove non c'è più nulla, compare uno Snap "Endpoint". A
  comando finito, lì non c'è nessun estremo. Prova
  `esplora_snap_dei_muri_che_seguono`. È il caso previsto da D6 e dai
  test S2-S3 del piano.

Entrambi in [../difetti-prioritari.md](../difetti-prioritari.md).

## 5. Completamento di B-0 (autorizzato dall'utente il 5/12)

Autorizzazione: "Procedi con DF-3, il completamento di B-0 e
successivamente B-1". Fatti i punti 3, 4 e 6 del piano e il test R5,
per quanto il banco permette. Il comportamento del programma non cambia
(un solo aggancio di prova, solo nei test, registra il disegno mostrato).

### 5.1 Verifica di equivalenza (punto 3; test E1, E2)

Test nel modulo `equivalenza` di `p7b0_tests.rs`, sul **disegno con cui
la pianta è stata davvero disegnata** nell'ultimo fotogramma (non su una
ricostruzione), in forma canonica (`plan_canon`), confrontato
**esattamente**, senza tolleranza:

| Test | Che cosa verifica |
|---|---|
| `what_move_rotate_scale_mirror_show_is_what_they_confirm` | Sposta, Ruota, Scala, Specchia su: un muro della casa (i muri collegati seguono), un muro multistrato, il gruppo misto del piano terra, una linea di disegno; tre posizioni finali ciascuno. In ogni fase il disegno mostrato è la pianta intera del modello mostrato; al clic il progetto confermato disegna esattamente ciò che era mostrato ed è, elemento per elemento, il modello mostrato |
| `what_offset_shows_is_what_it_confirms` | lo stesso per Offset (muro della casa e muro multistrato; le linee di disegno non si fanno in Offset in pianta, il comando lo dice) |
| `the_plan_follows_the_preview_one_frame_late` | il ritardo di un fotogramma descritto sotto (comportamento di oggi, fissato) |

In B-1 il "modello mostrato" diventerà il modello di anteprima: questi
test diranno se è disegnato intero, aggiornato e uguale al risultato.

**Scoperta: la pianta mostra l'anteprima con un fotogramma di ritardo
(OS-2).** Mentre il cursore si muove, il disegno di un fotogramma è
quello dell'anteprima del fotogramma prima: il programma prende il
disegno della pianta e solo dopo, nello stesso fotogramma, aggiorna
l'anteprima. A mouse fermo, il fotogramma dopo è allineato. Il clic
prende il punto attuale, quindi il risultato confermato è quello del
fotogramma successivo, non quello disegnato in quel momento (in pratica
la stessa cosa se il mouse è fermo al clic). A 165 Hz il ritardo è di
6 ms; con fotogrammi lenti (134 ms con 10.188 elementi selezionati nel
rapporto del 5/12) diventa visibile. Non corretto: B-1 deve lasciare il
disegno com'è. Registrato in [../difetti-prioritari.md](../difetti-prioritari.md).

**Scoperta: Specchia rifiuta il gruppo misto del piano terra della casa
d'esempio (OS-1)**, con il messaggio "Can't mirror that: element …
references missing element …", mentre Sposta, Ruota e Scala lo
accettano. Il modello è integro (nessun riferimento mancante): è la
copia specchiata a puntare a un elemento non copiato. Nessuna modifica
avviene, quindi nessun danno al progetto. Escluso da E1 con un rimando;
registrato, non corretto.

### 5.2 Calcolo di *T* (punto 4)

`creabim_geom::reach::reach(prima, dopo, fondo)`: gli elementi il cui
disegno può cambiare. Non usato ancora per disegnare (servirà a B-3).
Contiene:
- gli elementi cambiati (spostati, aggiunti, tolti, o cambiati perché
  seguono: muri allungati);
- ciò che li riferisce, anche indirettamente (porte e finestre, quote
  associate, etichette);
- gli elementi la cui **marca** cambia: le marche si numerano per
  posizione (in senso orario per livello) o per ordine, quindi spostare
  un muro può rinumerare finestre altrove (caso E4 del piano);
- i vicini disegnati entro 5 cm da dove un elemento cambiato è disegnato
  o si trova, prima o dopo (giunzioni, stanze, solai), con ciò che li
  riferisce;
- **tutte** le etichette, i cartellini e le note che la pianta sposta per
  non sovrapporli: si dispongono uno dopo l'altro, ognuno evitando i
  precedenti, quindi uno spostato può spostarne altri a catena. Trovato
  dal test: un cartellino di un muro lontano si sposta di 30-40 cm.

Test `every_element_outside_t_draws_as_before`: Sposta, Ruota, Scala,
Specchia, Offset sugli stessi scenari; ogni elemento fuori da *T* ha,
primitiva per primitiva, lo stesso disegno prima e dopo; *T* non è
tutta la pianta. Guasti intenzionali (5.4 del piano), verificati: senza
i vicini il test fallisce ("GF Loggia South" disegnato diversamente);
senza etichette e marche fallisce (cartellino "W09" spostato).

Dimensione di *T* (elementi disegnati nella pianta del piano terra):

| Scenario | Sposta | Ruota | Scala | Specchia | Offset |
|---|---|---|---|---|---|
| muro della casa | 151 su 195 | 140 su 195 | 127 su 195 | 80 su 201 | 76 su 201 |
| muro multistrato | 32 su 36 | 31 su 36 | 31 su 36 | 18 su 38 | 21 su 38 |
| gruppo misto | 192 su 195 | 191 su 195 | 191 su 195 | — (OS-1) | — |
| 1 linea | 33 su 198 | 33 su 198 | 33 su 198 | 30 su 199 | — |

*T* è volutamente largo ("nel dubbio *T* più grande"): marche ed
etichette, sempre dentro, pesano molto nella casa d'esempio, che ne ha
tante. Restringerlo è un lavoro di B-3, con questo test a guardia.

### 5.3 R5: il cursore esce dalla pianta durante il comando

`the_pointer_leaving_the_plan_and_back_changes_nothing`: Sposta, Ruota,
Scala, Specchia, Offset; in ogni fase il cursore esce dalla pianta (per
il banco: esce dalla finestra) e rientra. Il comando continua, il
progetto non cambia mentre il cursore è fuori, e il risultato finale è
identico, coordinata per coordinata, a quello senza uscita, in un solo
passo di annullamento.

**Non coperto:** il cursore che entra **nella vista 3D** durante il
comando. Il banco non sa disegnare la vista 3D (serve la GPU di eframe);
va provato a mano sul PC dell'utente nel collaudo di B-1.

### 5.4 Banchi nuovi (punto 6)

`bench_p7_b0_scenarios` (ignorato, si lancia in versione ottimizzata) e
la sua verifica breve `b0_benches_do_what_they_say` (nei test normali):
- 1 muro e 1 linea in BIM 8, 16 e 24 copie;
- Specchia e Offset di un muro della casa (il banco dei comandi ora li
  conosce, con le loro verifiche: l'originale resta, una copia segue);
- ognuno con OSNAP spento e acceso, e con e senza la **vista 3D accanto
  emulata**: a ogni fotogramma si raccolgono gli snap 3D come fa il
  programma per una vista 3D aperta, e il tempo si somma al fotogramma.
  Il disegno della vista 3D (GPU) non è compreso.

Già coperti da banchi esistenti: 10.000 linee e gruppo misto
(`bench_move_2d_lines`, `bench_move_bim_scenarios`), Ruota e Scala
(`bench_copy_rotate_scale`), maniglie in pianta (`bench_grip_drag`).
**Non coperti:** maniglie in 3D e spingi/tira (solo nella vista 3D).

Misure di base (profilo `fast`, contenitore a 4 core virtuali, OSNAP
spento, senza vista 3D; mediana del tempo per fotogramma durante
Sposta). Il banco completo (32 scenari) richiede circa un'ora, perché
oggi ogni fotogramma ricostruisce tutta la pianta: sono stati misurati i
primi quattro, poi fermato. Il confronto prima/dopo B-1 è fatto nello
stesso programma con l'interruttore dell'anteprima classica
([p7-b1-risultati.md](p7-b1-risultati.md)).

| Scenario | Elementi | ms per fotogramma (mediana) | p95 |
|---|---|---|---|
| BIM 8 copie: 1 muro | 1.680 | 475 | 687 |
| BIM 8 copie: 1 linea | 1.681 | 549 | 776 |
| BIM 16 copie: 1 muro | 2.720 | 1.507 | 2.074 |
| BIM 16 copie: 1 linea | 2.721 | 1.515 | 1.825 |

Spostare **una sola linea** costa quanto spostare un muro: la pianta
intera si ricostruisce a ogni fotogramma (modo M3). È il caso che B-2
(trasformazione delle primitive) deve risolvere.

## 6. Non fatto (da decidere)

- **Interruttore "anteprima classica"**: nasce con B-1 (D5).
- **R5 nella vista 3D**: prova a mano (vedi 5.3).
- **OS-1 e OS-2**: registrati, non corretti.
