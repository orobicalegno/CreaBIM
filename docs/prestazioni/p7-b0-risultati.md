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

## 5. Non fatto in questa fase (da decidere)

- **R5, passaggio del cursore tra pianta e 3D durante il comando**: il
  banco disegna solo la pianta; serve un banco con la vista 3D emulata
  o la prova con Xvfb.
- **Punti 3, 4 e 6 della fase B-0 del piano** (verifica di equivalenza
  "fondo + T", calcolo di T, banchi nuovi con la vista 3D): servono a
  confrontare il percorso nuovo con quello di oggi e a misurarli. Non
  rientravano nell'autorizzazione ("diagnosi di DF-1 e test di
  riferimento"); si propone di farli come primo passo di B-1, prima di
  ogni cambiamento, o di autorizzarli come completamento di B-0.
- **Interruttore "anteprima classica"**: nasce con B-1 (D5).
