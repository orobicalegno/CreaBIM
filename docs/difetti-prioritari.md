# Difetti funzionali prioritari

Difetti segnalati dall'utente o trovati lavorando che toccano la
precisione, l'integrità del progetto o il controllo del disegno. Hanno la
precedenza sulle nuove funzionalità (vedi `CLAUDE.md`, "Priorità").

Per ogni difetto:
- che cosa si osserva e dove;
- che cosa è dimostrato e che cosa no;
- le ipotesi da verificare, senza darle per vere;
- come si riproduce e come si verificherà la correzione.

Nessuna correzione si fa senza l'autorizzazione dell'utente. Ogni
correzione avrà un test che fallisce senza di essa.

| Codice | Difetto | Stato |
|---|---|---|
| DF-1 | Nei progetti complessi a volte servono due clic per acquisire un punto Snap | aperto; diagnosi B-0 del 5/12: due modi di perdere il clic dimostrati nel banco; primo rapporto di formato 6 dal PC dell'utente senza episodi; **correzione applicata** il 5/12 (punto alla pressione); **confermata dal collaudo finale** sul PC dell'utente il 9/12 (voce 1) |
| DF-2 | Durante Sposta e gli altri comandi che seguono il cursore, il salvataggio automatico salva la posizione provvisoria | **corretto** il 5/12 (autorizzato con la decisione D7) |
| DF-3 | Il salvataggio manuale (Ctrl+S, menu) e la copia di recupero alla chiusura, durante un comando, scrivono la posizione provvisoria | **corretto** il 5/12 (autorizzato dall'utente il 5/12); **confermato dal collaudo finale** il 9/12 (voci 2 e 3) |
| DF-4 | Durante Sposta, i muri collegati che si allungano offrono uno Snap nella posizione iniziale (obsoleta) e nessuno in quella attuale | **corretto** il 5/12 nella fase B-S di P-7 (D6, autorizzata dall'utente il 5/12), **collaudato** con esito positivo sul PC dell'utente il 5/12 |
| OS-1 | Specchia rifiuta il gruppo misto del piano terra della casa d'esempio ("references missing element"), che Sposta, Ruota e Scala accettano | osservazione registrata il 5/12 (B-0), nessun danno al progetto; non analizzata né corretta |
| DF-5 | Durante lo zoom in pianta il disegno cambia visibilmente spessore, consistenza e definizione; le campiture scompaiono e ricompaiono | segnalato dall'utente il 6/12 (collaudo B-2), confermato con un secondo video nel collaudo B-3; causa individuata (quattro meccanismi di navigazione); **corretto in B-5** (6/12): pianta disegnata dalla scheda grafica, scorciatoie tolte, ogni fotogramma in movimento identico a quello a vista ferma (test e prova inversa); **collaudato con esito positivo** il 7/12 sul PC dell'utente, nella configurazione grafica usata ([prestazioni/p7-b5-risultati.md](prestazioni/p7-b5-risultati.md)) |
| OS-2 | Mentre il cursore si muove, la pianta mostra l'anteprima del fotogramma precedente | osservazione registrata il 5/12 (B-0), fissata da un test; il 6/12 l'utente l'ha assegnata a **P-6**; **corretta in P-6** (7/12): la pianta mostra l'anteprima del fotogramma in cui il cursore si è mosso (test e prova inversa; interruttore nella diagnostica); **collaudata con esito positivo** il 7/12 sul PC dell'utente ([prestazioni/p6-risultati.md](prestazioni/p6-risultati.md)) |
| OS-3 | Il comando Offset (barra dei comandi di modifica) non accetta le linee di disegno (linee, polilinee, DXF) | registrato il 6/12 tra i comandi CAD da perfezionare in seguito; nessun danno al progetto; non corretto |
| CG-1 | In White Model restano segmenti delle linee di giunzione tra superfici apparentemente complanari e dello stesso materiale | criticità grafica segnalata dall'utente il 6/12 (collaudo B-4); presente anche con B-4 spento, quindi non dovuta a B-4; confermata nel collaudo B-5 (7/12); **corretta** il 7/12 (autorizzata dall'utente dopo il collaudo di P-6): due cause trovate nella ricerca delle giunzioni (lato della faccia cercato a 10 mm dentro triangoli più sottili; cuciture interne di una faccia), test e prove inverse; **collaudata con esito positivo** il 7/12 sul PC dell'utente: nove verifiche superate, linee residue scomparse (anteprima `volumen-anteprima-20261207-1707-9ee032f`) ([prestazioni/cg1-risultati.md](prestazioni/cg1-risultati.md)) |
| LX-1 | Su Fedora (pacchetto `.rpm`) i menu si aprono con zone nere attorno, i sottomenu su un rettangolo nero e a volte metà menu sparisce | segnalato dall'utente l'8/12 con un video (collaudo del pacchetto Fedora, voce 12); causa probabile individuata (trasparenza della finestrella dei menu non supportata su Linux); solo Linux, non Windows; c'era già prima della roadmap; **non corretto**, in attesa di decisione; per questo Volumen 1.0.0 stabile è solo per Windows |

## DF-1: nei progetti complessi a volte servono due clic per acquisire un punto Snap

**Segnalato:** dall'utente, 5 dicembre 2026, durante il collaudo di P-5
(eseguibile d9afb4e = 09b7d8c, Windows, Intel UHD, 3840 × 2160 al 150%).

**Che cosa si osserva**
- Nei progetti complessi, a volte, il primo clic non acquisisce il punto
  Snap e ne serve un secondo.
- Nei disegni semplici l'utente non l'ha mai visto succedere.

**Che cosa è dimostrato:** niente sulla causa. L'utente stesso indica
due direzioni possibili, prestazioni o sincronizzazione degli eventi.

**Che cosa dicono i rapporti del collaudo**
- Nei progetti in cui succede i fotogrammi sono lenti. Con Sposta su
  10.188 elementi, la mediana per fotogramma va da 120 a 210 ms
  ([p5-risultati.md](prestazioni/p5-risultati.md)); nei disegni
  semplici è sotto 20 ms.
- I rapporti non registrano i clic uno per uno. Non si può quindi dire
  da essi quale clic è andato perso, né perché.

**Ipotesi da verificare.** Vengono dalla lettura del codice e di egui
0.36; nessuna è provata.

- **H1. Punto mostrato diverso dal punto acquisito.**
  - Il segno dello Snap è calcolato nel fotogramma precedente al clic.
  - Il clic usa la posizione del puntatore del suo fotogramma
    (`Modal::step_inner`, `step_follow`), con lo Snap ricalcolato lì.
  - Con fotogrammi da 150-200 ms il puntatore può essersi spostato
    nel frattempo. Lo Snap acquisito può allora essere un altro punto,
    oppure nessuno, se il cursore è uscito dal raggio di aggancio.
  - All'utente sembra un clic perso.
- **H2. Clic letto come trascinamento.**
  - egui considera clic una pressione e un rilascio a meno di 6 punti di
    distanza e di 0,8 s (`max_click_dist`, `max_click_duration`).
  - Con fotogrammi lenti il tempo misurato tra pressione e rilascio
    cresce, perché è preso all'inizio dei fotogrammi.
  - Se la mano si muove durante la pressione, il clic diventa un
    trascinamento.
  - Durante Sposta, una pressione su un elemento selezionato può anche
    avviare un altro percorso (`press_on_selected` in `planview.rs`).
- **H3. Due clic ravvicinati letti come doppio clic.**
  - egui conta un doppio clic sotto 0,3 s.
  - Alcuni comandi trattano il doppio clic in modo proprio, per esempio
    per finire il comando. Va verificato quali comandi lo fanno e come
    interagisce con il clic singolo.
- **H4. Clic arrivato mentre il comando cambia fase**, per esempio tra
  il punto base e lo spostamento, o mentre la vista sotto il cursore
  cambia proprietario del comando (`mine` in `planview.rs`).

**Come si diagnostica (proposta, da autorizzare)**
1. Aggiungere al rapporto di diagnostica, per ogni clic:
   - i fotogrammi di pressione e rilascio;
   - se egui l'ha considerato un clic;
   - se il comando ha acquisito un punto;
   - la distanza tra il punto Snap mostrato e quello acquisito.
2. Un banco che simula fotogrammi lenti:
   - pressione e rilascio nello stesso fotogramma;
   - pressione e rilascio in fotogrammi diversi con un piccolo movimento;
   - progetto piccolo e casa + 10.000 linee.
   Per ogni caso il banco verifica che il punto acquisito sia quello
   mostrato.
3. Con i dati, scegliere la correzione.

**Diagnosi B-0 (5 dicembre 2026)**

*Strumenti.* Due prove nel banco senza interfaccia, con fotogrammi di
durata simulata (17, 200, 500 e 1000 ms), sette modi di cliccare
(pressione e rilascio in fotogrammi diversi o nello stesso; mano che
trema di 2-3, 5 e 8 punti; mouse ancora in arrivo; pressione tenuta per
3 fotogrammi), casa d'esempio e casa + 10.000 linee. Per ogni clic: se
il comando l'ha preso e la distanza tra il punto preso e il marcatore
Snap disegnato prima del clic. Risultati completi:
[prove/20261205-df1-clic-e-punto-snap.txt](prestazioni/prove/20261205-df1-clic-e-punto-snap.txt).
Test: `df1_clicks::esplora_clic_a_fotogrammi_lenti`,
`df1_clicks::esplora_punto_snap_preso` (ignorati, si lanciano a mano).

*Che cosa è dimostrato nel banco*
- **Due strade diverse per il clic.**
  - Muri, linee e gli altri strumenti di disegno, in pianta e in sezione,
    prendono il punto **alla pressione** del tasto (come AutoCAD).
  - Sposta, Ruota, Scala, Specchia, Offset, le maniglie, tutti i comandi
    nella vista 3D, gli strumenti nei prospetti e nelle assonometrie e
    gli schizzi prendono il punto **al rilascio**, e solo se egui conta un
    clic.
- **Alla pressione: nessun clic perso** in tutti i 56 casi, e il punto
  preso coincide con il marcatore Snap (scarto 0,000001 m, cioè
  l'arrotondamento dello schermo).
- **Al rilascio: il clic si perde in due casi**, con il progetto piccolo
  come con quello grande:
  - **la mano si sposta più di 6 punti** tra pressione e rilascio (egui
    lo considera un trascinamento);
  - **tra pressione e rilascio passano più di 0,8 s di "tempo dei
    fotogrammi"**. egui data ogni evento con l'inizio del fotogramma che
    lo legge: con fotogrammi lenti un clic normale sembra lungo. Nel
    banco: pressione e rilascio in due fotogrammi da 1 s, o pressione
    tenuta per tre fotogrammi da 500 ms.
- **Al rilascio, con la mano che si muove di 5 punti** (clic ancora
  contato), il punto preso è dove si rilascia, non il marcatore Snap
  mostrato: 0,17-0,19 m di scarto nel campione. Senza movimento lo
  scarto è zero.

*Che cosa non è dimostrato*
- Quale dei due casi succede sul PC dell'utente. Nei quattro rapporti
  del collaudo di P-5 nessun fotogramma supera 0,8 s (il più lungo
  506 ms, durante Sposta), quindi il secondo caso chiederebbe una
  pressione tenuta per più fotogrammi lenti; il primo (mano che si
  muove) non dipende dalla velocità, ma fotogrammi lenti rendono più
  probabile cliccare mentre la mano è ancora in movimento. I rapporti
  di formato 5 non registrano i clic: non si può dire di più.
- H3 (doppio clic) e H4 (clic durante il cambio di fase): non esaminate
  in questa fase; nessun indizio a favore nel banco.
- Il banco non usa una finestra vera né il mouse vero: gli eventi sono
  simulati.

*Registrazione dei clic nella diagnostica (formato 6).* Il rapporto
registra ora ogni pressione e ogni rilascio, il punto Snap mostrato, se
egui ha contato un clic e se il comando l'ha preso, con il conteggio dei
"secondi clic necessari"
([diagnostica-formati.md](prestazioni/diagnostica-formati.md)). Un
rapporto dal PC dell'utente, nel progetto complesso, dirà quale caso
succede davvero.

**Primo rapporto di formato 6 dal PC dell'utente (5/12, 13:11)**
[rapporti-utente/20261205-131112-43c1aef-formato6-df1-schermo-2560.txt](prestazioni/rapporti-utente/20261205-131112-43c1aef-formato6-df1-schermo-2560.txt).
- Eseguibile 43c1aef: è l'unione che la CI compila di 1b16a8a (fine di
  B-0) nella base 31de310, cioè l'anteprima di B-0.
- **Schermo diverso dai rapporti precedenti:** 2560 × 1600 a 165 Hz,
  scala 1,5 (prima: 3840 × 2160 a 60 Hz, scala 1,5).
- Progetto: 10.018 dettagli (linee) e il resto della casa; Sposta di
  10.188 elementi, OSNAP acceso. Durante lo spostamento: mediana 134 ms
  tra fotogrammi (8,2 fotogrammi al secondo), massimo 192 ms.
- **Clic:** due Sposta completi, ciascuno con punto base e punto di
  arrivo. Tutti e quattro presi al primo clic; nessun "secondo clic
  necessario".
  - Pressione → rilascio: 51, 54, 65 e 103 ms; movimento della mano tra
    pressione e rilascio: 0 punti in tre clic, 0,7 punti nell'ultimo.
    Sono clic "puliti": lontani dai due limiti di egui (6 punti,
    0,8 s) che nel banco fanno perdere il clic.
  - Punti base: marcatore Endpoint a 6,8 e 10,2 punti dal cursore,
    presi (stato del comando cambiato).
  - Il primo rilascio del rapporto (0 s, in alto sullo schermo, comando
    in attesa) è la fine di un clic cominciato prima della
    registrazione: non è un clic perso.
- **Che cosa dice:** in questa sessione le condizioni che nel banco
  fanno perdere il clic non si sono presentate, e nessun clic è andato
  perso. Non dice quale fosse la causa degli episodi segnalati né che
  DF-1 sia risolto: l'episodio non si è ripresentato durante la
  registrazione, e lo schermo era un altro.
- Il rapporto non contiene il punto acquisito in coordinate del
  modello: la coincidenza tra marcatore e punto preso si verifica nel
  banco, non da qui.

**Decisione dell'utente (5/12):** autorizzata la correzione
"acquisizione dei punti alla pressione del mouse", nel rispetto delle
condizioni già indicate (punto Snap mostrato = punto acquisito, test che
falliscono prima e passano dopo, nessuna regressione su selezione,
trascinamenti, doppio clic, clic destro). DF-1 resta aperto finché il
collaudo sul PC dell'utente non lo conferma.

**Correzione (proposta, poi autorizzata il 5/12)**
- Tutti i comandi che prendono un punto (Sposta, Ruota, Scala,
  Specchia, Offset, maniglie, comandi nella vista 3D, prospetti e
  assonometrie, schizzi) lo prendono **alla pressione**, nel punto e con
  lo Snap della pressione, come già fanno gli strumenti di disegno in
  pianta. La selezione con Seleziona resta al clic (premere e trascinare
  vuol dire finestra di selezione).
- Il punto preso è quello del marcatore mostrato: nessun ricalcolo al
  rilascio.
- Test che falliscono oggi e passeranno dopo: i casi persi del banco
  (mano che si muove 8 punti; fotogrammi da 1 s; pressione tenuta tre
  fotogrammi da 500 ms) per Sposta, Ruota, maniglie e un comando 3D,
  con il punto preso uguale al marcatore.
- Rischi da controllare: trascinamenti che oggi partono da una pressione
  durante un comando (`press_on_selected`), doppio clic per finire,
  clic destro; tutti già coperti o da coprire con test prima.
- Dove: è il percorso del clic che P-7 fase B-1 rifà; si può fare prima,
  in un commit a sé, o dentro B-1. Da decidere con l'utente.

**Correzione applicata (5 dicembre 2026, autorizzata)**
- **Pianta e sezioni:** Sposta, Ruota, Scala, Specchia, Offset, copie
  con Ctrl, Duplica e le maniglie avviate dalla palette prendono il
  punto **alla pressione** del tasto, nella posizione della pressione,
  con lo Snap di quel punto (quello del marcatore). Shift+clic per
  aggiungere o togliere elementi al punto base funziona anch'esso alla
  pressione (`planview::primary_press`).
  - La pressione che conclude un comando gli appartiene: finché il tasto
    resta premuto, e nel fotogramma del rilascio, le viste non ne fanno
    altro (niente selezione, niente finestra di selezione;
    `hold_after_point`). Una nuova pressione la libera subito.
  - Se il comando parte nello stesso fotogramma in cui il cursore entra
    nella vista e preme, quella pressione è il suo primo punto.
- **Vista 3D:** lì il trascinamento col tasto sinistro ruota la vista,
  quindi il punto si prende **al rilascio**, ma **nella posizione e con
  lo Snap della pressione**, senza limite di tempo (i fotogrammi lenti
  non fanno più perdere il clic). Se la mano si sposta più di 6 punti è
  una rotazione e non prende punti, come prima (`point_click_3d`).
- **Non cambiati:** gli strumenti di disegno in pianta e sezione (già
  alla pressione); la selezione (resta al clic); il clic destro; gli
  strumenti di disegno nella vista 3D, Allinea, gli schizzi, le
  etichette e le note nelle assonometrie, che prendono ancora il punto
  al rilascio. Per questi ultimi non c'è un episodio segnalato né una
  prova nel banco: si valuteranno solo con l'autorizzazione dell'utente.
- **Diagnostica:** il riepilogo del blocco [Clic] conta ora il clic
  intero (preso se cambia lo stato alla pressione o al rilascio).

**Test** (falliscono senza la correzione, verificato):
- `move_takes_each_point_as_the_button_goes_down`: mano che trema 8
  punti, fotogrammi da 1 s, pressione tenuta per tre fotogrammi da
  0,5 s, clic normale; il muro si sposta esattamente della differenza
  tra i due marcatori Snap (scarto sotto 0,00001 m);
- `the_press_that_places_a_move_selects_nothing_after`: rilascio e
  trascinamento dopo la pressione che posa non cambiano la selezione
  (fallisce togliendo `point_held`);
- `a_press_as_the_move_starts_is_its_base_point` (fallisce togliendo la
  ripresa del primo fotogramma);
- `a_3d_command_click_is_where_the_button_went_down_however_slow`
  (regola del 3D, solo la funzione: il banco non disegna la vista 3D,
  che ha bisogno della scheda grafica).

Il test del rapporto `the_diagnostics_list_each_click_with_the_snap_shown`
è stato cambiato di proposito: ora il clic di Sposta è preso alla
pressione, non al rilascio.

**Non verificato:** la vista 3D con una vera scheda grafica; il
comportamento sul PC dell'utente. DF-1 resta aperto fino al collaudo.

**Rapporto con P-7 fase B.** Il requisito "corrispondenza esatta tra il
punto Snap visualizzato e quello acquisito al clic" è tra quelli di P-7
fase B. Il piano ([p7-piano.md](prestazioni/p7-piano.md), fase B-0)
propone di fare la diagnosi di DF-1 per prima, perché P-7 cambia proprio
il percorso del clic.

**Collaudo della correzione**
- Il banco del punto 2 passa.
- Sul PC dell'utente, nello stesso progetto complesso, nessun clic perso
  in una serie di prove.
- Il nuovo rapporto deve mostrare ogni clic acquisito, con lo stesso
  punto mostrato.

## DF-2: il salvataggio automatico salva la posizione provvisoria durante un comando

**Trovato:** il 5 dicembre 2026, preparando il piano di P-7 fase B
(leggendo il codice), poi confermato con una sonda provvisoria.

**Che cosa succede**
- Durante Sposta, Ruota, Scala, Specchia, Offset e gli altri comandi
  che seguono il cursore, la modifica provvisoria è scritta nel
  documento a ogni fotogramma (`LiveEdit`).
- Il salvataggio automatico (`App::autosave`) si ferma durante il
  trascinamento delle maniglie (`dragging()`), ma non durante questi
  comandi.
- Se l'intervallo del salvataggio automatico scade a metà comando, la
  copia automatica (`<nome>.autosave.creabim`) contiene gli elementi
  nella posizione provvisoria, che l'utente non ha confermato.
- Il file del progetto non è toccato: il salvataggio automatico scrive
  solo la copia.

**Che cosa è dimostrato.** La sonda (casa d'esempio, Sposta di un muro,
punto base cliccato, cursore mosso, poi salvataggio automatico con
l'intervallo scaduto) ha scritto la copia, e nella copia il muro è nella
posizione provvisoria, non in quella originale:
[prove/20261205-sonda-salvataggio-automatico-durante-sposta.txt](prestazioni/prove/20261205-sonda-salvataggio-automatico-durante-sposta.txt).
La sonda non è stata salvata nel codice.

**Che cosa non è verificato**
- Il salvataggio manuale durante un comando (Ctrl+S, menu): può darsi
  che segua lo stesso percorso. Va provato.
- Gli altri comandi oltre a Sposta: dal codice passano dallo stesso
  punto, ma non sono stati provati.

**Correzione (5 dicembre 2026, autorizzata con la decisione D7)**
- Il salvataggio automatico aspetta finché il progetto contiene qualcosa
  di non confermato, cioè qualcosa che Esc o Annulla tolgono:
  - un'anteprima di un comando (Sposta, Ruota, Scala, Specchia, Offset,
    modifica di vertici e lati);
  - le copie lasciate con Ctrl;
  - la copia di Duplica non ancora posata;
  - una faccia spinta o tirata;
  - una maniglia trascinata (era già così);
  - un'opzione di stile mostrata in anteprima sui disegni.
- Appena il comando finisce (posato o annullato), il salvataggio
  automatico riparte e scrive lo stato confermato.
- Codice: `App::unconfirmed`, `Modal::shows_unconfirmed`,
  `previewing_styles`.

**Test** (ognuno fallisce senza la parte di correzione che protegge;
verificato togliendo una condizione alla volta):
- `df2_autosave::the_autosave_holds_only_what_was_confirmed`:
  - copia salvata durante Sposta: nessuna, oppure il progetto confermato;
  - dopo Esc: la copia, riaperta, ha il muro dov'era;
  - dopo il posizionamento: la copia ha il muro posato;
  - dopo Annulla: la copia torna com'era.
- `df2_autosave::the_autosave_holds_no_copy_not_yet_placed`: Duplica
  (anche prima di muovere il mouse) e copie con Ctrl, durante e dopo Esc.
- `a_face_being_pushed_is_not_confirmed_until_placed` (spingi/tira).
- `the_autosave_holds_no_style_previewed` (anteprima di uno stile).

Il "recupero" della copia automatica è l'apertura del file
`<nome>.autosave.creabim`: i test lo riaprono e ne confrontano il
contenuto.

In modo definitivo, P-7 fase B-1 toglierà la modifica provvisoria dal
documento per tutti i comandi insieme
([p7-piano.md](prestazioni/p7-piano.md)).

## DF-3: il salvataggio manuale durante un comando scrive la posizione provvisoria

**Trovato:** il 5 dicembre 2026, verificando il punto lasciato aperto in
DF-2 ("il salvataggio manuale durante un comando: va provato").

**Che cosa succede (provato con una sonda provvisoria, non salvata nel
codice)**
- Casa d'esempio, Sposta di un muro, punto base cliccato, cursore
  mosso, poi salvataggio del progetto (`save_file`, lo stesso percorso di
  Ctrl+S e del menu File › Salva): il file del progetto contiene il muro
  nella posizione provvisoria, e il progetto risulta salvato.
- Premendo poi Esc il muro torna dov'era e il progetto risulta di nuovo
  modificato: se si chiude senza salvare, sul disco resta la posizione
  mai confermata.
- La copia di recupero scritta alla chiusura (`recovery_copy`) segue la
  stessa strada e scrive anch'essa la posizione provvisoria.
- Ctrl+S durante un comando non è bloccato (in `app.rs`, la scorciatoia
  chiama `save()` senza guardare se un comando è in corso).

**Che cosa non è verificato:** gli altri comandi oltre a Sposta (dal
codice passano dallo stesso punto, come per DF-2); il comportamento sul
PC dell'utente.

**Correzione proposta (non applicata, da autorizzare)**
- Durante uno stato non confermato (lo stesso `App::unconfirmed` di
  DF-2), Salva e Salva con nome salvano lo **stato confermato**: si
  toglie temporaneamente la modifica provvisoria, si salva, la si
  rimette; in alternativa più semplice, Salva aspetta la fine del comando
  e lo dice nella riga di stato.
- La copia di recupero alla chiusura scrive lo stato confermato.
- Test: Salva durante Sposta, Duplica, copie con Ctrl, spingi/tira e
  anteprima di stile; il file riaperto deve essere uguale al progetto
  confermato; dopo Esc il progetto non deve risultare salvato con uno
  stato diverso da quello sul disco.

Con P-7 fase B-1 (anteprima fuori dal documento) il problema sparisce
alla radice; la correzione circoscritta serve fino ad allora.

**Correzione applicata (5 dicembre 2026, autorizzata)**
- **Salva e Salva con nome durante un comando** che mostra qualcosa di
  non confermato (Sposta, Ruota, Scala, Specchia, Offset, Duplica, copie
  con Ctrl, spingi/tira, maniglie trascinate, stile in anteprima): non
  salvano e lo dicono nella riga di stato ("The project was not saved: a
  command is in progress. Finish it (click) or cancel it (Esc), then
  save."). Il file resta quello di prima e il comando continua. È il
  comportamento di AutoCAD, che non salva durante un comando.
- **Chiusura del programma:** con Salva nella finestra "Salvare le
  modifiche?" e nella copia di recupero (chiusura non passata da quella
  finestra) il comando in corso viene prima annullato, come farebbe Esc
  (`App::drop_unconfirmed`); poi si scrive lo stato confermato. Ciò che
  era confermato (per esempio uno Sposta già posato) resta.
- Scelta più semplice tra le due proposte: salvare lo stato confermato
  lasciando proseguire il comando avrebbe richiesto di togliere e
  rimettere l'anteprima, con più rischi; con la fase B-1 la questione
  sparisce, perché l'anteprima non sarà più nel progetto.

**Test** (falliscono senza la parte di correzione che proteggono,
verificato togliendone una alla volta):
- `df3_save::save_during_a_command_writes_nothing_and_says_so`: Sposta,
  Duplica, copie con Ctrl; il file resta com'era, il messaggio c'è, il
  comando continua; dopo Esc Salva funziona;
- `df3_save::the_recovery_copy_and_the_close_save_hold_only_what_was_confirmed`:
  gli stessi tre casi, dopo uno Sposta già posato: la copia di recupero
  e il Salva della finestra di chiusura contengono esattamente lo stato
  confermato.

La prova `sonda_df3_salva_durante_sposta` passa ora dal comando Salva
dell'utente e mostra il comportamento corretto.

**Non verificato:** Salva con nome (il banco non può rispondere alla
finestra di scelta del file: il rifiuto avviene prima che si apra, nello
stesso modo di Salva); il PC dell'utente.

**Notato, non cambiato:** dopo Esc il progetto risulta ancora "da
salvare" anche se è uguale al file; era così anche prima.

## DF-4: Snap obsoleto dei muri che seguono durante un comando

**Trovato:** il 5 dicembre 2026, in B-0, con la prova
`esplora_snap_dei_muri_che_seguono` (`p7b0_tests.rs`, ignorata, si lancia
a mano). Uscita in
[prove/20261205-b0-prove.txt](prestazioni/prove/20261205-b0-prove.txt).

**Che cosa succede nel banco** (casa d'esempio, Sposta del muro sud di
1,28 m verso l'interno; il muro est, collegato, si accorcia e il suo
estremo va da (11; 0) a (11; 1,28)):
- cursore vicino all'estremo **attuale** del muro est: nessuno Snap di
  estremo (solo "On grid/level");
- cursore vicino all'estremo **iniziale** (11; 0), dove ormai il muro
  non c'è: Snap "Endpoint";
- comando finito, nuovo Sposta di un altro muro: all'estremo attuale c'è
  lo Snap "Endpoint", a quello iniziale no (solo un'intersezione delle
  linee di riferimento).

**Che cosa vuol dire:** durante il comando i punti di aggancio dei muri
che seguono sono quelli raccolti all'inizio (il punto D6 del piano:
"mai nella posizione iniziale"). Un clic su quel marcatore prenderebbe
un punto che non esiste più: non verificato con un clic, ma il banco
DF-1 mostra che un clic fermo prende esattamente il marcatore.

**Non verificato:** altri comandi (Ruota, maniglie); sul PC
dell'utente; in 3D.

**Correzione** (5 dicembre 2026, fase B-S di P-7, autorizzata
dall'utente; dettagli in
[prestazioni/p7-bs-risultati.md](prestazioni/p7-bs-risultati.md)):
durante un comando o un trascinamento gli Snap raccolti all'inizio
restano; quelli degli elementi cambiati nel modello (i muri che
seguono, le aperture in essi) e disegnati diversamente da allora sono
tolti e presi dal disegno attuale, a ogni fotogramma, in pianta e in
3D. Di questi restano agganciabili i punti e i bordi che non si
muovono (l'estremo lontano del muro che segue); quelli che si muovono
con il cursore sono esclusi, perché un marcatore lì inseguirebbe il
cursore (D6: "esclusi correttamente"). Nessuno Snap resta nella
posizione iniziale. Un muro solo ritagliato (non cambiato nel modello)
resta agganciabile com'era, perché il suo marcatore non sparisca fra
un fotogramma e l'altro (D1).

Test: `df4_no_snap_is_left_where_the_walls_that_follow_were` (fallisce
senza la correzione: prova inversa fatta), più i test di equivalenza
S2/S3 della fase B-S.

**Precisazione sulla prova di B-0:** il cursore portato "vicino
all'estremo attuale" sposta anche il muro (durante Sposta il muro segue
il cursore), quindi quella metà della prova non diceva molto. Il test
nuovo controlla direttamente che gli Snap in uso siano quelli del
disegno mostrato, fotogramma per fotogramma.

## OS-1: Specchia rifiuta un gruppo misto BIM

**Trovato:** il 5 dicembre 2026, completando B-0 (test di equivalenza).
Nel banco, casa d'esempio, selezione "gruppo misto" del piano terra (130
elementi: muri con porte e finestre, solai, pilastri, travi, scale,
ringhiere, fondazioni…). Specchia, dopo i due punti della linea, non
mostra nulla e il clic non conferma: il messaggio dice "Can't mirror
that: element … references missing element … (1 selected element can't
take this and stays put)". Sposta, Ruota e Scala sullo stesso gruppo
funzionano.

**Che cosa è dimostrato:** il modello è integro (nessun elemento
riferisce un elemento assente); il progetto non cambia. Specchia, che
lascia l'originale e fa una copia specchiata, produce una copia che
punta a un elemento non copiato.

**Non verificato:** quale elemento lo provoca; altri progetti; il PC
dell'utente.

**Correzione:** nessuna senza autorizzazione. Nei test di equivalenza
il caso è escluso con un rimando (`refused` in `p7b0_tests.rs`).

## OS-2: la pianta mostra l'anteprima con un fotogramma di ritardo

**Trovato:** il 5 dicembre 2026, completando B-0. Nel banco, durante
Sposta: il disegno di un fotogramma è quello dell'anteprima del
fotogramma precedente, perché il programma prende il disegno della
pianta prima di aggiornare l'anteprima nello stesso fotogramma. A mouse
fermo il fotogramma dopo è allineato.

**Effetto:** il muro disegnato è un fotogramma indietro rispetto al
cursore (6 ms a 165 Hz; più di 100 ms con fotogrammi lenti). Il clic
prende il punto attuale: se il mouse si è appena mosso, il risultato è
quello del fotogramma successivo, non quello disegnato. Non riguarda il
punto Snap (DF-1), che è calcolato e mostrato nello stesso fotogramma.

**Test:** `the_plan_follows_the_preview_one_frame_late` fissa il
comportamento di oggi; va cambiato apposta se si decide di correggerlo.

**Correzione:** nessuna per ora. B-1 non deve cambiare il disegno; la
correzione (aggiornare l'anteprima prima di disegnare) si può proporre
dopo B-1, con l'autorizzazione dell'utente.

**Decisione del 6 dicembre:** l'utente ha assegnato OS-2 alla fase
**P-6**. Fino ad allora resta com'è; B-2 non l'ha cambiato (test
`made_from_the_fondo_the_plan_still_follows_a_frame_late`).

**Corretta in P-6 (7 dicembre):** la pianta prepara prima tutto ciò che
dipende dal cursore (comando, maniglie, Snap, clic) e disegna il
modello alla fine del suo lavoro, con l'anteprima di quel fotogramma.
Test `the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in`
(fallisce con P-6 spento: prova inversa). I due test che fissavano il
ritardo ora lo provano con P-6 spento (cambiati apposta). Resta un
fotogramma indietro la colonna delle proprietà (per esempio le
coordinate del muro che si sposta), perché è disegnata prima della
pianta: non è stata toccata. Dettagli in
[prestazioni/p6-risultati.md](prestazioni/p6-risultati.md). Da
collaudare sul PC dell'utente.

**Collaudo (7 dicembre):** superato sul PC dell'utente (anteprima
`volumen-anteprima-20261207-1217-d74397c`, dieci verifiche).

## OS-3: Offset non accetta le linee di disegno

**Trovato:** il 5 dicembre 2026, preparando le misure di B-2. Il comando
Offset (quello di Sposta, Ruota, Scala, Specchia) lavora su muri, travi,
griglie, separatori di stanza, solai, tetti, schizzi e altri elementi
BIM, ma non sulle linee di disegno (linee, polilinee, archi, elementi
importati da DXF): per loro la funzione `creabim_core::offset::offset`
risponde "non si può" e il comando non mostra nulla. Le linee di disegno
hanno un Offset a parte, nei comandi di disegno 2D (con la distanza),
che non è stato toccato.

**Che cosa è dimostrato:** il comportamento, nel banco; il progetto non
cambia. Nelle misure di B-2 l'Offset è misurato su un muro.

**Decisione del 6 dicembre:** registrato tra i comandi CAD da
perfezionare in seguito. Nessuna correzione senza autorizzazione; non è
una fase della roadmap.

## DF-5: lo zoom in pianta cambia spessori e definizione del disegno

**Segnalato:** il 6 dicembre 2026 dall'utente, durante il collaudo di
B-2, con due registrazioni dello schermo e il rapporto
[prestazioni/rapporti-utente/20261206-100803-c366c28-collaudo-b2.txt](prestazioni/rapporti-utente/20261206-100803-c366c28-collaudo-b2.txt).
Durante l'ingrandimento e la riduzione gli oggetti sembrano ridisegnarsi
in modo evidente: cambiano spessore, consistenza e definizione. Il
rapporto mostra latenze basse (mediana 4,9 ms) e nessuna ricostruzione
completa della pianta: non è un problema di velocità.

**Che cosa mostrano le registrazioni** (fotogrammi estratti e
confrontati qui): le linee sottili grigie e sfumate diventano, durante
lo zoom, nere, seghettate e più grosse; dopo che la rotella si ferma
tornano sottili e sfumate. Tra un fotogramma e l'altro lo spessore
cambia anche a scatti.

**Causa (analisi del codice in sola lettura, non ancora provata con un
test):** durante lo zoom e il pan la pianta usa una rappresentazione
"di navigazione" diversa da quella definitiva, per andare veloce con i
disegni DXF grandi. Tre meccanismi:

1. **Disegno riusato e ingrandito.** Per 0,35 s dopo ogni scatto di
   rotella o spostamento (`nav_until`, `planview.rs` righe 1364 e
   1440), la pianta non viene ridisegnata: si riusano i triangoli già
   calcolati all'ultimo disegno (`nav_mesh`, righe 1694-1730) e li si
   ingrandisce o rimpicciolisce finché il rapporto di scala resta tra
   0,5 e 2. Con i triangoli si ingrandisce tutto ciò che invece
   dovrebbe restare fisso sullo schermo:
   - **spessori**: le linee hanno spessori in pixel (1 px le linee in
     vista, 1,8 px quelle tagliate…); durante lo zoom diventano da 0,5
     a 2 volte tanto;
   - **antialiasing**: la sfumatura dei bordi (circa 1 px) si allarga
     o si stringe insieme alla linea;
   - **arrotondamento ai pixel**: le linee allineate ai pixel all'ultimo
     disegno non lo sono più dopo l'ingrandimento, quindi appaiono più
     sfocate o più dure;
   - **testi**: le lettere sono immagini già pronte; ingrandite o
     ridotte appaiono sfocate o sgranate;
   - **tratteggi e campiture**: tratti e intervalli dei tipi di linea in
     pixel si allungano o si accorciano.

   Superato il rapporto 2 (o 0,5) la pianta viene ridisegnata da capo
   con spessori giusti: è il **salto** visibile. Quando la rotella si
   ferma, 0,35 s dopo, viene ridisegnata di nuovo: secondo salto.
2. **Antialiasing spento durante la navigazione.** In `app.rs` (righe
   13866-13868) la sfumatura dei bordi (in egui *feathering*) è spenta
   per tutta la durata di `nav_until`. I ridisegni fatti durante lo zoom
   (al superamento dei rapporti 0,5 e 2) sono quindi seghettati e
   appaiono più scuri e spessi; alla fine tornano sfumati. È la
   differenza più evidente nelle registrazioni.
3. **Elementi scelti per lo schermo.** All'ultimo disegno si scartano
   gli elementi fuori dalla vista (più un margine di 8 px) e i testi
   alti meno di 1,5 px (`worth_drawing`, riga 6928). Riducendo con il
   disegno riusato, ai bordi mancano elementi fino al ridisegno; i
   testi piccoli compaiono o spariscono ai ridisegni.

**Aspetti verificati nel codice:**
- spessori: fissi in pixel nel disegno definitivo, scalati in quello di
  navigazione (causa);
- arrotondamento ai pixel: perso nel disegno ingrandito (causa);
- antialiasing: spento durante la navigazione (causa principale);
- suddivisione in triangoli (tessellazione) di archi e cerchi: fatta
  all'ultimo disegno e ingrandita; a ingrandimento 2 gli archi possono
  mostrare i segmenti (concausa minore);
- livelli di dettaglio: non ce ne sono altri oltre alla scelta degli
  elementi visibili e dei testi troppo piccoli (punto 3);
- campiture: disegnate con linee in pixel, quindi stesse cause del
  punto 1;
- testi: ingranditi come immagini (punto 1), scelti per dimensione
  (punto 3);
- rappresentazione dinamica e definitiva: diverse **solo nella
  navigazione** (zoom e pan); durante i comandi (B-1, B-2) il disegno
  mostrato è quello definitivo, tratto per tratto.

**Esisteva prima delle ottimizzazioni?** Sì. Il disegno riusato e
l'antialiasing spento sono stati introdotti il 20 novembre 2026 (commit
bd00e3a, "big drawings zoom and pan fast"), il segnale `nav_until` il 19
novembre (0ffaf85): prima della priorità sulla fluidità (28 novembre) e
di tutte le fasi P e P-7. B-2 non ha toccato questo percorso. Non
verificato su una versione vecchia sul PC dell'utente.

**Non è una questione di presentazione dei fotogrammi** (P-6 riguarda
quando e come si mostra un fotogramma): la causa è nel modo in cui la
pianta viene disegnata durante la navigazione. Per questo la correzione
va nella fase **B-5** (disegno 2D su GPU), dove zoom e pan cambiano solo
la trasformazione e gli spessori in pixel e l'antialiasing restano
costanti, senza bisogno di riusare triangoli ingranditi.

**Come si verificherà la correzione:** un test che, a scale diverse
durante lo zoom, confronta spessori, antialiasing e testi con quelli del
disegno a mouse fermo (deve fallire con il codice di oggi); misure di
zoom e pan prima e dopo sui DXF grandi, per non perdere la velocità
ottenuta il 20 novembre; prova sul PC dell'utente con la GPU vera.

**Seconda registrazione (6 dicembre, collaudo di B-3).** L'utente ha
confermato il difetto con un nuovo video, archiviato in forma compressa
(senza audio, stessa risoluzione) in
[prestazioni/video/20261206-142221-collaudo-b3-df5-zoom.mp4](prestazioni/video/20261206-142221-collaudo-b3-df5-zoom.mp4).
L'originale è di 30 MB, 16 s, 2440 × 1524. Si vede, durante lo zoom:
- le campiture tratteggiate dei muri tagliati scompaiono, resta solo il
  fondo grigio, e ricompaiono quando la rotella si ferma;
- i contorni cambiano spessore e intensità;
- alcuni dettagli (porte, arredi, testi) mancano per qualche
  fotogramma.

**Quarto meccanismo**, trovato rileggendo il codice dopo il secondo
video (in sola lettura): **campiture sospese durante la navigazione.**
In `planview.rs` (riga 7009, funzione di disegno delle zone tagliate) le
linee del tratteggio non vengono disegnate mentre la vista si muove
(`!navigating()`): si vede solo il riempimento grigio, e il tratteggio
torna 0,35 s dopo l'ultimo scatto di rotella. È voluto, per velocità,
dal commit 0ffaf85 del 19 novembre. Spiega la scomparsa delle campiture;
i dettagli che mancano per qualche fotogramma restano spiegati dai punti
1 e 3 (disegno riusato preparato per una vista diversa, elementi
scartati fuori dallo schermo o troppo piccoli), non provato con un test.

**Requisiti vincolanti per la correzione**, dati dall'utente il 6
dicembre: sono riportati nel piano, fase B-5
([prestazioni/p7-piano.md](prestazioni/p7-piano.md)). In particolare
nessuna scomparsa temporanea di campiture, testi, quote, simboli e
dettagli, e prestazioni ottenute dall'efficienza del motore grafico, non
peggiorando temporaneamente il disegno: i quattro meccanismi qui sopra
vanno quindi tolti, non attenuati.

**Correzione:** rinviata a B-5 per decisione dell'utente (6 dicembre,
confermata dopo il collaudo di B-3).

**Correzione (6 dicembre, fase B-5).** Linee, campiture, retini e simboli
della pianta sono tenuti sulla scheda grafica in coordinate del disegno;
zoom e pan cambiano solo la vista. Le quattro scorciatoie qui sopra sono
tolte quando il nuovo disegno è attivo (interruttore "Pianta su scheda
grafica (B-5)", acceso per impostazione). Un test confronta, dopo zoom
lenti e rapidi e pan lenti e rapidi su CAD e BIM, l'ultimo fotogramma in
movimento con quello a vista ferma nella stessa posizione: identici
(triangoli, testi, quote, simboli). Con il vecchio percorso lo stesso
test fallisce (481 pezzi disegnati in movimento contro 5214). Non ancora
provato su una scheda grafica vera: collaudo sul PC dell'utente, vedi
[prestazioni/p7-b5-risultati.md](prestazioni/p7-b5-risultati.md).

## CG-1: residui delle linee di giunzione in White Model

**Registro delle criticità grafiche.** Le criticità grafiche sono difetti
della rappresentazione che non toccano la precisione né l'integrità del
progetto. Hanno codice CG.

**Segnalato:** il 6 dicembre 2026 dall'utente, durante il collaudo di
B-4 (anteprima `volumen-anteprima-20261206-1810-8929ac4`), con
un'immagine. L'immagine **non è arrivata** in questa sessione: va
archiviata in `docs/prestazioni/video/` (o accanto a questo registro)
appena l'utente la rimanda.

**Che cosa si osserva:** in White Model restano alcuni segmenti delle
linee di giunzione tra superfici che sembrano complanari e dello stesso
materiale. Gli stili "modello" (White Model, Maquette) dovrebbero
nascondere queste giunzioni (interruttore "giunzioni" spento).

**Che cosa è dimostrato:**
- con l'interruttore B-4 spento le linee restano (prova dell'utente);
- i test di B-4 mostrano che il 3D con B-4 acceso è uguale, bit per bit,
  a quello di prima: il difetto viene da prima di B-4.

**Ipotesi da verificare** (non date per vere): la ricerca delle giunzioni
(`creabim-geom/src/flush.rs`) riconosce una giunzione solo quando lo
spigolo coincide con quello di una faccia vicina; segmenti residui
possono venire da spigoli che coincidono solo in parte (facce divise in
modo diverso dalle due parti), da piccole differenze numeriche, o da
superfici quasi ma non esattamente complanari.

**Da fare quando sarà autorizzato:** riprodurre con il progetto
dell'immagine, verificare anche in Maquette, un test che fallisce con
il codice di oggi. **Non corretto** per decisione dell'utente.

**Correzione (7 dicembre 2026, autorizzata dall'utente dopo il collaudo
di P-6).** Riprodotto sulla casa d'esempio in White Model e Maquette
(scheda grafica software). Delle ipotesi sopra, quella giusta è la
divisione delle facce, ma non come supposto: la causa principale è che
il programma cercava il lato della faccia 10 mm all'interno del
triangolo che contiene lo spigolo, e lungo le linee di solaio i
triangoli sono spesso più sottili di 10 mm; la seconda sono le cuciture
interne di una stessa faccia divisa in pezzi che non si incontrano
vertice con vertice. Corrette solo nel modo di decidere se la linea si
disegna, senza toccare la geometria né il modello. Test nuovi, prove
inverse, immagini prima/dopo, misure e limiti in
[prestazioni/cg1-risultati.md](prestazioni/cg1-risultati.md).

**Collaudo (7 dicembre 2026):** superato sul PC dell'utente con
l'anteprima `volumen-anteprima-20261207-1707-9ee032f`: tutte le nove
verifiche del §7 sono andate bene, le linee di giunzione residue sono
scomparse.

## LX-1: menu con zone nere su Fedora

**Segnalato dall'utente l'8 dicembre 2026**, provando il pacchetto Fedora
della versione di riferimento (`Volumen-1.1.2_20261207-x86_64.rpm`,
commit 21f0157, voce facoltativa 12 della checklist del collaudo
finale). Video di 50 secondi:
[prestazioni/video/20261208-161539-fedora-menu-neri.mp4](prestazioni/video/20261208-161539-fedora-menu-neri.mp4)
(ricompresso; l'originale `.webm` è nella chat), fotogrammi principali in
[prestazioni/prove/finale/fedora-menu-neri-fotogrammi.jpg](prestazioni/prove/finale/fedora-menu-neri-fotogrammi.jpg).
PC dell'utente: Fedora con GNOME, schermo ad alta risoluzione (la
registrazione è 2682 × 1794).

**Che cosa si vede nel video**
- Menu View: aprendo un sottomenu (3D view visibility, Underlay,
  Workspace) per un attimo il menu principale sparisce e al suo posto c'è
  un **grande rettangolo nero**; il sottomenu compare dentro il nero
  (1–7 s).
- Menu Strumenti › Zoom: il sottomenu è giusto, ma sopra di esso resta un
  **rettangolo nero** grande quanto lo spazio vuoto sopra il sottomenu
  (21–37 s).
- Menu Strumenti, passando su Layer: la **parte alta del menu diventa
  nera** e restano visibili solo le ultime tre voci (41–48 s).
- Menu Window: bordi neri a destra e sotto (49 s).
- Le voci, quando si vedono, sono giuste e rispondono; nessuna chiusura
  improvvisa del programma.
- Nello stesso video GNOME avvisa che **Firefox è stato chiuso perché la
  memoria era quasi piena**. Non è dimostrato che dipenda da Volumen; da
  annotare (vedi sotto).

**Causa probabile (dal codice; non dimostrata sul PC dell'utente)**
- I menu sono una pagina web in una piccola finestra sopra il programma.
  Quella finestra è un rettangolo che contiene il menu e lo spazio per i
  sottomenu; le parti senza menu sono **trasparenti**, così si vede il
  programma sotto (`webui.rs`: `with_transparent(pane == Pane::Popup)`,
  introdotto il 12/11/2026 con la finestra "Save the changes", commit
  0844b14, quindi **prima della roadmap**).
- Su Windows la trasparenza funziona (WebView2). Su Linux la finestrella
  è una finestra figlia GTK/X11 (il programma gira in XWayland:
  `main.rs`, `GDK_BACKEND=x11`) e le finestre figlie **non possono essere
  trasparenti** sopra quella del programma: le parti trasparenti escono
  **nere**.
- Prova qui, con il pacchetto e uno schermo virtuale (senza scheda
  grafica né compositore): i menu si aprono bene ma i **quattro angoli
  arrotondati** di ogni menu sono neri, cioè lo stesso fenomeno in
  piccolo ([prestazioni/prove/finale/fedora-menu-xvfb-angoli.png](prestazioni/prove/finale/fedora-menu-xvfb-angoli.png)).
  I grandi rettangoli neri del video e la metà di menu che sparisce non
  si sono riprodotti qui: dipendono probabilmente da come WebKitGTK
  ridisegna con la scheda grafica vera e lo schermo ad alta risoluzione
  (ridisegna solo la parte cambiata e il resto resta "vuoto", cioè nero).

**Che cosa non è dimostrato**
- Che la trasparenza sia l'unica causa (la metà di menu che sparisce può
  avere una seconda causa nel ridisegno di WebKitGTK).
- Che il difetto ci fosse già nelle anteprime precedenti **sul PC
  dell'utente** (il codice lo fa pensare: per verificarlo basta provare
  l'archivio Linux del 26/11, `volumen-anteprima-20261126-1110-6f6f94f`).
- Il legame con la memoria piena.

**Classificazione**
- Per la versione stabile **Windows**: **non riguarda** Windows (il
  codice è diverso e il collaudo su Windows è superato).
- Per una versione stabile **anche Fedora**: sarebbe **bloccante**, perché
  i menu sono il modo principale di usare il programma.

**Strade possibili (da decidere con l'utente; nessuna fatta)**
1. Su Linux, finestrella dei menu non trasparente e grande esattamente
   quanto il menu aperto (niente spazio vuoto); un sottomenu in una
   seconda finestrella. Tocca il codice dei menu: va provato con i test
   dei menu e su Windows non deve cambiare nulla.
2. Su Linux, angoli dei menu non arrotondati e sfondo uguale al menu
   (rimedio parziale: toglie gli angoli neri, non i grandi rettangoli).
3. Per ora pubblicare la stabile **solo per Windows** e registrare LX-1
   come limite noto della versione Linux.

**Dati utili da chiedere all'utente (facoltativi):** versione di Fedora
e se la sessione è Wayland; memoria del PC; le righe del Terminale
avviando con `volumen`; la stessa prova con l'archivio del 26/11.

