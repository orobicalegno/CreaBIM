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
| DF-1 | Nei progetti complessi a volte servono due clic per acquisire un punto Snap | aperto, causa non dimostrata |
| DF-2 | Durante Sposta e gli altri comandi che seguono il cursore, il salvataggio automatico salva la posizione provvisoria | **corretto** il 5/12 (autorizzato con la decisione D7) |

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
