# P-7: anteprima separata dalla modifica del modello (piano)

**Roadmap conclusa il 9 dicembre 2026.** Collaudo finale superato e Volumen 1.0.0 stabile pubblicata: vedi [../stabile-1.0.0/README.md](../stabile-1.0.0/README.md). A3 e A4 restano non fatte; nessun'altra fase prevista senza nuova autorizzazione.

Stato:
- **fase A**: A1 e A2 fatte e collaudate
  ([p7a-risultati.md](p7a-risultati.md)); A3 e A4 non fatte;
- **fase B**: piano aggiornato il 5 dicembre 2026, **impostazione
  approvata dall'utente** il 5 dicembre, con le decisioni D1-D8
  (sezione 8.1). B-0 e la correzione di DF-2 fatti il 5 dicembre
  ([p7-b0-risultati.md](p7-b0-risultati.md)); B-0 completato e B-1
  fatta il 5 dicembre, su autorizzazione dell'utente
  ([p7-b1-risultati.md](p7-b1-risultati.md)), **collaudata con esito
  positivo sul PC dell'utente** (dieci verifiche superate; anteprima di
  riferimento `volumen-anteprima-20261205-1519-e41ce8e`). B-S (con DF-4)
  fatta il 5 dicembre ([p7-bs-risultati.md](p7-bs-risultati.md)),
  **collaudata con esito positivo** (sei verifiche superate; anteprima
  di riferimento `volumen-anteprima-20261205-1907-28a92f3`). B-2
  autorizzata e fatta il 5 dicembre
  ([p7-b2-risultati.md](p7-b2-risultati.md)), **collaudata con esito
  positivo** il 6 dicembre (sette verifiche superate; anteprima di
  riferimento `volumen-anteprima-20261206-0001-c338da2`). B-3 autorizzata
  e fatta il 6 dicembre ([p7-b3-risultati.md](p7-b3-risultati.md)),
  **collaudata con esito positivo** il 6 dicembre (sette verifiche
  superate; anteprima di riferimento
  `volumen-anteprima-20261206-1308-4dbae62`). B-4 autorizzata e fatta
  il 6 dicembre ([p7-b4-risultati.md](p7-b4-risultati.md)),
  **collaudata con esito positivo** il 6 dicembre (otto verifiche
  superate; anteprima di riferimento
  `volumen-anteprima-20261206-1810-8929ac4`; un'osservazione grafica
  indipendente da B-4, CG-1). B-5 autorizzata e fatta il 6 dicembre
  ([p7-b5-risultati.md](p7-b5-risultati.md)), con la correzione di DF-5,
  **collaudata con esito positivo** il 7 dicembre (dieci verifiche
  superate; anteprima di riferimento
  `volumen-anteprima-20261206-2353-e0530db`). P-6 autorizzata e fatta
  il 7 dicembre ([p6-risultati.md](p6-risultati.md)): OS-2 corretto,
  **collaudata con esito positivo** il 7 dicembre (dieci verifiche
  superate; anteprima di riferimento
  `volumen-anteprima-20261207-1217-d74397c`). Con questo collaudo
  l'utente considera **conclusa la roadmap di ottimizzazione generale
  del motore**; prima della versione stabile ha autorizzato solo la
  correzione di CG-1. Piano di collaudo finale del motore preparato, non
  eseguito ([collaudo-finale-motore.md](collaudo-finale-motore.md)).
  CG-1 corretta il 7 dicembre e **collaudata con esito positivo** lo
  stesso giorno (nove verifiche superate; versione di riferimento
  9ee032f) ([cg1-risultati.md](cg1-risultati.md)). L'utente ha
  autorizzato soltanto il collaudo finale del motore: parte eseguibile
  nell'ambiente di sviluppo fatta il 7/12, tutto superato, nessun
  difetto nuovo; resta la checklist sul PC
  ([collaudo-finale-esito.md](collaudo-finale-esito.md)).

La prima versione del piano (3 dicembre) è nella storia del repository
(commit 158c340). Questa versione:
- tiene conto di A1, A2 e P-5 e dei collaudi dell'utente del 5 dicembre;
- riscrive la fase B secondo i requisiti dati dall'utente il 5 dicembre.

Le misure dei banchi sono di Linux, solo CPU, profilo `fast`. Quelle del
PC dell'utente vengono dai suoi rapporti di diagnostica. Le stime dei
benefici non sono promesse: ogni fase le verifica con misure prima e
dopo.

## 1. Dove va il tempo oggi (dopo A1, A2, P-5)

### 1.1 Sul PC dell'utente

Casa + 10.000 linee, Sposta di tutti i 10.188 elementi, mouse in
movimento, mediana per fotogramma. Fonte: i quattro rapporti del 5/12
([p5-risultati.md](p5-risultati.md)).

| Parte | Con la vista 3D, OSNAP acceso | Con la vista 3D, OSNAP spento | Senza vista 3D |
|---|---|---|---|
| Interfaccia, totale | 207,5 ms (5 FPS) | 145,2 ms (7 FPS) | 120,5-132,1 ms (8 FPS) |
| Pianta ricostruita da zero | 75,3 ms | 78,6 ms | 72,9-74,7 ms |
| Modifica provvisoria del modello | 29,5 ms | 28,9 ms | 28,2-34,2 ms |
| Vista 2D (disegno, snap, comando) | 45,0 ms | 41,6 ms | 40,9-51,1 ms |
| Snap 3D raccolti di nuovo | 49,3 ms | 0,00 ms (P-5) | — |
| Scena 3D: costruzione in sottofondo e caricamento | 7,2 ms in 9 fotogrammi su 10 | 7,5 ms in 1 su 2 | — |

### 1.2 Nei banchi

Mediana per fotogramma
([misure-grezze/dopo-p5-214211f.txt](misure-grezze/dopo-p5-214211f.txt),
[misure-grezze/p5-snap3d.txt](misure-grezze/p5-snap3d.txt)). La macchina
di quel giorno variava del ±20%.

| Scenario | Totale | Pianta ricostruita | Modifica del modello | Vista 2D |
|---|---|---|---|---|
| Sposta 1 linea su casa + 10.000 | 107-132 ms | 96-115 ms | 0,2 ms | 9,4 ms |
| Sposta 1000 linee su 10.000 | 111-117 ms | 95-97 ms | 2,8-3,0 ms | 12,5 ms |
| Sposta 10.000 linee su 10.000 | 143-148 ms | 96 ms | 27-28 ms | 43-44 ms |
| Sposta 1 muro, casa (640 elementi) | 20-22 ms | 14-19 ms | 0,1 ms | 2,8-3,4 ms |
| Muro con giunzione (il vicino segue) | 20 ms | 14 ms | 0,1 ms | 2,9 ms |
| Progetto grande BIM (24 copie), 1 muro | 2,6-3,4 s | 2,6-3,3 s | 3,9 ms | 78 ms |
| Progetto grande, gruppo misto di 3.250 | 2,7-3,6 s | 2,7-3,6 s | 15-16 ms | 96-100 ms |

Accanto alla pianta, con la vista 3D aperta e OSNAP acceso, gli snap 3D
costano in più 52-66 ms (casa) e 340 ms (BIM 8 copie) per fotogramma.

### 1.3 Che cosa ne segue

1. **Il costo maggiore dipende dalla grandezza del progetto, non da cosa
   si sposta.** Ogni fotogramma il modello cambia revisione, e a ogni
   revisione si rifanno da zero:
   - la pianta (75 ms sul PC; 2,6-3,4 s nel progetto grande);
   - gli snap 3D, se OSNAP è acceso (49 ms sul PC; 340 ms in BIM 8);
   - la scena 3D, in sottofondo.

   Spostare 1 linea costa quasi quanto spostarne 10.000. Tutto questo
   sparisce se il modello non cambia durante il comando: è lo scopo
   della fase B.
2. **Il resto cresce con il numero di elementi spostati:**
   - modifica del modello: 28 ms con 10.000 elementi;
   - disegno della vista 2D: 41-51 ms con 10.000 linee;
   - mesh 3D.

   Per i grandi spostamenti servono anche la trasformazione delle
   primitive già pronte e il disegno su GPU.
3. **La fase A ha già tolto le crescite più gravi.** La pianta BIM 16
   copie scende da 3,0 a 1,3 s. Restano A3 (pulizia degli incroci dei
   muri e divisione dei solai, con un indice spaziale) e A4 (la pianta
   usa la scena 3D intera).

   La prima versione del piano metteva tutta la fase A prima della
   fase B, perché la fase B costruiva un "fondo" all'inizio del
   trascinamento. In questa versione il fondo è il disegno già pronto
   della vista (sezione 3.4), quindi l'inizio non costa una
   ricostruzione. A3 e A4 restano utili per altri due momenti:
   - la conferma (una ricostruzione completa, come oggi);
   - l'indice spaziale, che serve anche alla fase B-3.

## 2. Obiettivo e requisiti

**Obiettivo.** Separare l'anteprima dinamica dalla modifica definitiva
del modello, perché gli elementi seguano il cursore con la massima
fluidità e precisione.

L'architettura deve essere:
- comune a elementi CAD e BIM, in 2D e in 3D, per quanto è tecnicamente
  appropriato;
- valida per tutti i comandi che oggi modificano il modello durante il
  movimento, non solo per Sposta e non solo per le linee.

Deve funzionare sia per pochi elementi in un progetto grande sia per
migliaia di elementi spostati insieme.

**Requisiti inderogabili** e come il piano li soddisfa:

| Requisito | Come | Verifica |
|---|---|---|
| Corrispondenza geometrica tra anteprima e risultato confermato | Ciò che si conferma è esattamente ciò che l'anteprima ha mostrato: stessi elementi, calcolati dalle stesse funzioni di oggi (3.1) | test E1, E2 |
| Conservazione di dipendenze BIM, raccordi, stratigrafie, aperture, quote | Alla conferma la transazione è quella di oggi (stessi `joins::follow`, stessi elementi); durante il movimento le dipendenze sono nell'insieme toccato *T* (3.3) | test E3, E4 |
| Punto Snap visualizzato = punto acquisito al clic | Diagnosi di DF-1 per prima; il punto mostrato e quello acquisito vengono dallo stesso calcolo (3.6) | test S1 e banco dei fotogrammi lenti |
| Nessun riferimento Snap obsoleto | Gli snap di ciò che cambia (*T*) sono tolti dagli snap fermi; quelli dei vicini che seguono si prendono dalla loro posizione attuale (3.6) | test S2, S3 |
| Passaggio tra vista 2D e 3D durante un comando | L'anteprima appartiene al comando, non alla vista: tutte le viste mostrano la stessa (3.5) | test R5 |
| Conservazione di tutti gli strumenti di precisione | Shift, assi, inserimento numerico, Ctrl, Ortho, passo, punto di partenza non cambiano: cambiano la trasformazione come oggi | test R1-R4 (fissati prima, in B-0) |
| Esc, Annulla, Ripeti, inserimento numerico | Esc butta l'anteprima; il modello non è mai stato toccato. Alla conferma un solo passo di annullamento, come oggi | test R1, R2 |
| Nessuna modifica definitiva prima della conferma | Il documento non cambia durante il comando: revisione, elenco di annullamento, salvataggio e salvataggio automatico vedono il progetto com'era (3.1) | test R6 |
| Conservazione delle ottimizzazioni precedenti e della reattività | Tutti i banchi prima e dopo; percorso di oggi come riserva e come riferimento nei test | banchi, test di P-1…P-5, W-1…W-3, A1, A2 |

## 3. L'architettura

### 3.1 Il principio: l'anteprima esce dal documento

Oggi tutti i comandi che seguono il cursore passano da un solo punto:
`LiveEdit` (`modal.rs`). Ogni fotogramma:
- toglie il passo provvisorio del fotogramma prima;
- ne aggiunge uno nuovo al documento.

Lo usano:
- Sposta, Ruota, Scala, Specchia, Offset, Copia e Duplica (`Modal`);
- la modifica di un vertice o di un lato (`Mode::Grip`);
- spingi/tira delle facce (3D);
- le maniglie in pianta e in 3D (`handles.rs`).

I comandi che disegnano (muro, linea, polilinea…) non toccano il modello
fino al clic: il loro elastico è già un'anteprima separata e costa 1,5 ms
per fotogramma.

Con P-7 fase B, `LiveEdit` è sostituito da un'**anteprima**:
- tiene gli originali e gli elementi "come sarebbero". Questi sono
  calcolati dalle stesse funzioni di oggi: la trasformazione del
  comando, poi `joins::follow` per i muri collegati;
- **il documento non cambia**: stessa revisione, nessun passo
  provvisorio;
- alla conferma (clic o Invio) l'anteprima diventa una transazione,
  costruita dagli stessi elementi dell'ultimo fotogramma mostrato, e
  si registra una volta, con un passo di annullamento, come oggi alla
  fine.

Conseguenze dirette, per tutti i comandi insieme:
- niente pianta, scena 3D e snap rifatti per una revisione nuova a ogni
  fotogramma;
- Esc non deve togliere niente;
- il salvataggio e il salvataggio automatico durante un comando vedono
  il progetto senza modifiche provvisorie.

  Oggi il salvataggio automatico si ferma durante il trascinamento delle
  maniglie, ma **non** durante Sposta e gli altri comandi
  (`App::autosave`, `dragging()`). Una sonda provvisoria del 5/12 l'ha
  confermato: durante Sposta la copia automatica contiene la posizione
  provvisoria del muro, non quella originale
  ([prove/20261205-sonda-salvataggio-automatico-durante-sposta.txt](prove/20261205-sonda-salvataggio-automatico-durante-sposta.txt)).
  È registrato come difetto DF-2 in
  [difetti-prioritari.md](../difetti-prioritari.md) (decisione D7).

### 3.2 Comune a CAD e BIM, 2D e 3D

L'anteprima non sa che comando l'ha prodotta: riceve gli originali e
gli elementi trasformati. Ogni vista e ogni servizio la legge allo
stesso modo:
- pianta, sezione e prospetto;
- vista 3D;
- snap;
- proprietà;
- quote temporanee.

Ciò che cambia da caso a caso è solo **come la si mostra**. Lo decide,
per elemento e per trasformazione, una sola funzione. Nel dubbio sceglie
il modo più sicuro:

| Modo | Per | Costo per fotogramma |
|---|---|---|
| **M1. Trasformazione** delle primitive già pronte (2D) o della mesh (3D) | elementi il cui disegno trasformato è il disegno trasformato: linee, polilinee, archi, cerchi; muri, solai e oggetti spostati senza vicini che cambiano. In 3D vale anche con la rotazione | proporzionale alle primitive spostate; su GPU quasi costante |
| **M2. Ricostruzione locale** dell'insieme toccato *T* con la stessa pipeline della pianta | muri con giunzioni, aperture, stanze, solai, controsoffitti, quote associate, etichette; testi, campiture e tipi di linea che non si trasformano in modo rigido | proporzionale a *T*, non al progetto |
| **M3. Percorso di oggi** (modello modificato e pianta intera) | casi non ancora coperti, *T* troppo grande, interruttore "anteprima classica" | come oggi |

M3 resta sempre disponibile:
- come riserva;
- come riferimento nei test di equivalenza;
- come uscita sicura sul PC dell'utente (interruttore).

### 3.3 L'insieme toccato *T*

*T* = *M* ∪ *D*:
- *M*: gli elementi che il comando cambia;
- *D*: quelli il cui disegno cambia quando *M* cambia.

*D* ha tre parti:
1. **Dipendenze per riferimento.** Aperture nei muri spostati, quote
   associate, etichette, giunzioni. Si trovano con l'indice dei
   riferimenti inversi di P-1 (`Model::dependents`).
2. **Vicini che seguono.** I muri collegati che si allungano
   (`joins::follow`): sono già tra gli elementi dell'anteprima.
3. **Vicini geometrici**, nella posizione **attuale** di *M*, non solo
   in quella iniziale:
   - stanze racchiuse e loro aree, controsoffitti (A1), solai divisi
     dai muri;
   - muri la cui pulizia degli incroci cambia;
   - marche numerate per posizione.

   Cambiano mentre *M* si muove, quindi si ricalcolano quando
   l'ingombro di *M* entra in zone nuove. Per farlo serve un indice
   spaziale per livello, lo stesso di A3.

Se *T* diventa "quasi tutto" (un livello spostato, una regola che
rinumera tutto) si usa M3.

### 3.4 Il fondo e il disegno di *T*

- **Fondo.** È il disegno della vista alla revisione d'inizio del
  comando, già costruito e già in memoria: l'inizio del comando non
  costa una ricostruzione. Ogni primitiva del disegno porta già l'id
  del suo elemento (`PlanItem`, verificato). Il fondo si mostra senza
  le primitive degli elementi di *T*.
- **Disegno di *T*.** Ogni fotogramma si disegna sopra il fondo, con M1
  o M2.
- **Migliaia di elementi** (per esempio 10.188 linee):
  - con M1 il disegno di *M* si prepara una volta e ogni fotogramma si
    trasforma;
  - gli elementi trasformati si calcolano solo dove servono: alla
    conferma, per le letture (lunghezze, angoli) e per M2;
  - i 28 ms della modifica del modello spariscono;
  - restano i 41-51 ms del disegno di 10.000 linee, che si tolgono
    spostando il disegno sulla GPU (fase B-5).
- **Pochi elementi in un progetto grande** (1 muro su 3.760): M2 su un
  *T* di pochi elementi. Il costo non dipende dal progetto.

### 3.5 Vista 3D, sezioni, prospetti, cambio di vista

- **3D su GPU.**
  - Le mesh di *M* si disegnano con una trasformazione: niente scena
    ricostruita.
  - Solo gli elementi di *D* (muri che si allungano, aperture) si
    ricostruiscono, in sottofondo come oggi.
  - Serve che `render3d.rs` sappia disegnare un oggetto con una sua
    trasformazione su tutti i backend, OpenGL compreso.
- **Sezioni, prospetti, viste 3D software.**
  - Oggi si rifanno in sottofondo a ogni revisione.
  - Con la fase B non ci sono revisioni durante il comando: si
    aggiornano alla conferma, oppure a frequenza ridotta dall'anteprima
    (decisione D3).
- **Passaggio tra 2D e 3D durante un comando.**
  - L'anteprima appartiene al comando: ogni vista mostra la stessa.
  - Le regole di oggi su quale vista guida il comando (il punto base
    segue il cursore in un'altra vista; dopo il punto base il comando
    resta alla sua vista, `mine` e `follows` in `planview.rs`) restano
    uguali e vengono fissate da test in B-0 prima di toccarle.

### 3.6 Snap

**Oggi**:
- In pianta, durante lo spostamento, gli snap sono fermi a quelli
  dell'inizio. Ne sono esclusi *M* e le sue dipendenze per riferimento.
- I muri che seguono (`joins::follow`) non sono dipendenze per
  riferimento: dalla lettura del codice, i loro punti restano agganciabili
  nella posizione iniziale. Sarebbe un riferimento obsoleto, da
  confermare con un test in B-0.
- Nella vista 3D, durante un comando nella pianta, gli snap si rifanno a
  ogni revisione (49 ms sul PC con OSNAP acceso). Sono quindi sempre
  aggiornati, ma costosi.

**Con la fase B**, in tutte le viste:
1. **Snap fermi**:
   - raccolti alla revisione d'inizio, senza gli elementi di *T*;
   - non cambiano durante il comando, perché il modello non cambia;
   - non contengono nulla di ciò che si muove o si allunga, quindi
     niente di obsoleto.
2. **Snap mobili**:
   - i punti dei vicini che seguono (*D*), presi dall'anteprima nella
     posizione attuale;
   - pochi, quindi si possono rifare a ogni fotogramma;
   - se agganciarli o escluderli lo decide l'utente (D6).
   - *M* resta non agganciabile, come oggi: non ci si aggancia a ciò che
     si sta spostando.
3. **Snap 3D con OSNAP acceso** (richiesta del 5/12):
   - si tengono gli snap fermi e si aggiornano solo quelli mobili;
   - il costo scende da 49 ms (PC) e 340 ms (BIM 8) per fotogramma a
     quello di *D*;
   - nessun riferimento resta congelato: ciò che cambia è esattamente
     *D*, rifatto a ogni fotogramma.
4. **Variante anticipata (B-S)**, possibile anche prima della
   separazione, sull'architettura di oggi:
   - a ogni revisione si raccolgono di nuovo solo gli elementi la cui
     mesh è cambiata, non tutta la scena;
   - richiede che lo snap sappia togliere i punti di un elemento;
   - beneficio simile, rischio diverso: decisione D4.
5. **OSNAP acceso o spento durante il comando:**
   - si comporta come dopo P-5;
   - riacceso, gli snap fermi si raccolgono alla revisione d'inizio,
     senza *T*.
6. **Punto mostrato = punto acquisito** (DF-1):
   - il clic oggi ricalcola lo snap nel suo fotogramma, alla posizione
     del puntatore di quel fotogramma;
   - con fotogrammi lenti la posizione può essere cambiata rispetto al
     segno visto (ipotesi H1 in
     [difetti-prioritari.md](../difetti-prioritari.md));
   - prima si misura che cosa succede davvero (B-0), poi si sceglie la
     correzione;
   - per esempio, calcolare lo snap alla posizione esatta del clic
     dentro l'evento, e disegnare il segno dallo stesso calcolo.
7. **Dopo la conferma** il modello ha una revisione nuova e gli snap si
   raccolgono una volta, come oggi.

### 3.7 Strumenti di precisione, annullamento, inserimento numerico

- Shift, X/Y/Z, inserimento numerico, Ctrl (copia), Ortho, passo, punto
  di partenza, quote temporanee e letture cambiano la trasformazione
  come oggi. Il codice dei comandi non cambia in questa parte.
- **Esc** butta l'anteprima. Oggi toglie il passo provvisorio
  (`discard_step`): con la fase B non c'è nulla da togliere.
- **Annulla e Ripeti** dopo la conferma: un solo passo, come oggi. Il
  comportamento di Ctrl+Z durante un comando viene fissato da un test
  in B-0 e conservato.
- La finestra con Salva/Annulla (`in_dialog`) e la ripetizione dei
  comandi (Invio, clic destro) restano come sono: sono aree delicate
  (`CLAUDE.md`) e i loro test esistenti devono passare.

### 3.8 Proprietà e colonna di sinistra durante il comando

Oggi mostrano i valori provvisori, perché il modello è cambiato. Con la
fase B mostrano il modello, che non cambia fino alla conferma. Si
possono:
- (a) calcolare dall'anteprima, solo per gli elementi selezionati;
- (b) aggiornare alla conferma.

È una scelta dell'utente: decisione D2.

## 4. Le fasi

Regole comuni a ogni fase:
- ogni fase ha il suo commit, o i suoi commit di un argomento ciascuno;
- misure prima e dopo nelle stesse condizioni, su progetti piccoli,
  medi e grandi;
- test di equivalenza e antiregressione (sezione 5);
- verifica dei menu e dell'interfaccia (pagine dei menu, Xvfb);
- collaudo sul PC dell'utente prima di passare alla fase dopo;
- **ripristino indipendente**: ogni fase si può spegnere da sola (con
  l'interruttore e con la funzione che sceglie il modo) e annullare con
  un `git revert` del suo commit, senza toccare le altre.

| Fase | Che cosa | Cambia il comportamento? | Beneficio atteso (stima) | Rischio |
|---|---|---|---|---|
| **B-0** | Basi e diagnosi | no | nessuno, ma rende le fasi dopo verificabili | basso |
| **B-1** | Anteprima fuori dal documento, disegnata ancora con M3 | no (stesso disegno) | integrità: nessuna modifica prima della conferma; meno lavoro sull'annullamento | medio |
| **B-S** | Snap fermi + mobili in pianta e in 3D | solo snap più corretti (nessun punto obsoleto) | 3D con OSNAP acceso: −49 ms sul PC, −340 ms in BIM 8 | medio |
| **B-2** | M1 in pianta: trasformazione delle primitive (CAD e BIM rigidi) | no (stesso disegno) | casa + 10.000 linee, senza vista 3D (o con B-S e B-4 fatte): da 120-130 ms a 45-60 ms; 1 linea su 10.000: da 110-130 ms a 10-15 ms | medio |
| **B-3** | M2 in pianta: ricostruzione locale di *T* (BIM con dipendenze) | no (stesso disegno) | 1 muro nel progetto grande: da 2,6-3,4 s a decine di ms; 1 muro nella casa: da 20 a 5-10 ms | alto |
| **B-4** | 3D su GPU con la trasformazione; sezioni e prospetti secondo D3 | no | vista 3D durante lo spostamento: da 10-80 ms a pochi ms | medio-alto (GPU vera) |
| **B-5** | Disegno 2D su GPU: fondo pronto, *T* trasformato | no | 10.000 linee spostate: vista 2D da 41-51 ms a pochi ms | medio-alto (GPU vera) |

### B-0. Basi e diagnosi (nessun cambiamento visibile)

1. **Diagnosi di DF-1** (decisione D1):
   - nel rapporto di diagnostica, per ogni clic: pressione, rilascio,
     clic secondo egui, punto acquisito sì/no, distanza tra il punto
     mostrato e quello acquisito;
   - un banco con fotogrammi lenti simulati.
2. **Comportamenti di oggi fissati da test**, prima di toccarli:
   - Esc, Annulla e Ripeti durante e dopo un comando;
   - inserimento numerico, Shift, X/Y/Z, Ctrl, F3 a metà comando;
   - passaggio del cursore tra pianta e 3D in ogni fase del comando;
   - snap dei muri che seguono;
   - salvataggio e salvataggio automatico durante un comando.

   Dove il comportamento di oggi è sbagliato (per esempio il salvataggio
   automatico, DF-2), il test lo documenta come "attuale, forse
   sbagliato" ([regressioni.md](../regressioni.md)). Non lo fissa come
   giusto.
3. **Verifica di equivalenza.** Il disegno canonico di P-7 A
   (`plan_canon`) confronta "fondo + *T*" con la pianta intera del
   modello modificato.
4. **Calcolo di *T*** e il suo test: ogni elemento fuori da *T* ha lo
   stesso disegno con e senza la modifica.
5. **Interruttore "anteprima classica"** nelle impostazioni di
   diagnostica, scritto nel rapporto.
6. **Banchi nuovi**, con la vista 3D (emulata) e OSNAP acceso e spento:
   - pochi elementi in un progetto grande: 1 muro e 1 linea in BIM 8,
     16 e 24 copie;
   - migliaia di elementi: 10.000 linee, gruppo misto di 3.250;
   - Ruota, Specchia, Scala, Offset;
   - maniglie in pianta e in 3D;
   - spingi/tira.

### B-1. Anteprima fuori dal documento

- `LiveEdit` non scrive più nel documento.
- Per non cambiare ancora il disegno, le viste disegnano con M3 da un
  **modello di anteprima**: una copia del modello con gli elementi
  dell'anteprima al loro posto, costruita solo quando l'anteprima
  cambia.
- Il disegno è identico per costruzione (stessa pipeline, stessi
  elementi).
- Il costo della copia va misurato: con 10.000 elementi deve stare sotto
  i 28 ms della modifica provvisoria di oggi. Altrimenti B-1 e B-2 si
  fanno insieme, solo per i casi M1.
- Beneficio: soprattutto di integrità (requisito "nessuna modifica prima
  della conferma"). In velocità circa neutro.
- Collaudo: tutti i comandi della sezione 3.1, Esc, Annulla e Ripeti,
  salvataggio durante un comando.

### B-S. Snap fermi e mobili (pianta e 3D)

Come nella sezione 3.6. Può venire subito dopo B-1, oppure prima, nella
variante anticipata (decisione D4).

### B-2. Trasformazione delle primitive in pianta (M1)

- Prima Sposta e Copia, poi Ruota e Specchia, poi le maniglie che
  spostano senza deformare.
- La funzione che sceglie il modo decide le eccezioni:
  - testi che restano leggibili;
  - campiture ancorate;
  - tipi di linea ancorati all'inizio;
  - scale non uniformi.

  Nel dubbio, M3.

**Come è stata fatta** ([p7-b2-risultati.md](p7-b2-risultati.md)):
invece di trasformare i tratti già disegnati, si ridisegnano solo gli
elementi cambiati, con le stesse funzioni della pianta intera, dentro il
disegno del progetto com'era (il fondo); le eccezioni qui sopra escono
quindi giuste da sé. Il disegno è uguale alla pianta intera, tratto per
tratto; nel dubbio, pianta intera (M3).

### B-3. Ricostruzione locale in pianta (M2)

- Muri con giunzioni a L, T e croce; stratigrafie e risvolti; aperture;
  stanze, solai, controsoffitti; quote associate, etichette, marche.
- È la parte più delicata.
- Serve l'indice spaziale per livello (lo stesso di A3: conviene
  autorizzare A3 insieme o prima).
- La pipeline deve saper disegnare un sottoinsieme con il suo contesto.

**Come è stata fatta** ([p7-b3-risultati.md](p7-b3-risultati.md)): *T*
(con i vicini dei vicini) ridisegnato su una copia del modello con ciò che
sta entro 1 m e con le marche del progetto intero, messo al suo posto nel
fondo tratto per tratto o a blocchi; controllo sul fondo; nel dubbio
pianta intera. L'indice spaziale (A3) non è servito. Elementi BIM nuovi
(Offset, Specchia, copie con Ctrl): pianta intera, come prima.

### B-4. Vista 3D, sezioni e prospetti

- Mesh di *M* trasformate sulla GPU; *D* ricostruito in sottofondo.
- Sezioni e prospetti secondo D3.
- Prova obbligatoria sul PC dell'utente: qui il 3D gira solo su un
  renderer software.

Fatta il 6 dicembre: [p7-b4-risultati.md](p7-b4-risultati.md). Sulla
scheda grafica restano i dati del progetto confermato; a ogni movimento
si ricostruiscono (su un filo di lavoro) solo gli elementi che la
modifica può toccare, e si mandano solo i loro pezzi. Sezioni e
prospetti secondari secondo D3 **non** sono stati toccati: restano come
prima, da decidere a parte.

### B-5. Disegno 2D su GPU

- Il fondo diventa una mesh pronta sulla GPU, rifatta solo con zoom e
  pan.
- Ogni fotogramma si disegna solo *T*, con la sua trasformazione.
- Prova obbligatoria sul PC dell'utente, con scale di Windows diverse.
- Comprende la correzione di **DF-5** (zoom in pianta: spessori,
  antialiasing e testi che cambiano durante lo zoom; vedi
  [../difetti-prioritari.md](../difetti-prioritari.md)): con il disegno
  sulla GPU, zoom e pan cambiano solo la trasformazione, con spessori in
  pixel e antialiasing costanti.

**Requisiti vincolanti** (dati dall'utente il 6 dicembre 2026, dopo il
collaudo di B-3; valgono per tutta B-5, non solo per DF-5):
1. continuità della rappresentazione grafica durante zoom e pan;
2. antialiasing coerente durante il movimento e a movimento terminato;
3. rispetto degli spessori grafici impostati dal progettista;
4. nessuna scomparsa temporanea ingiustificata di campiture, testi,
   quote, simboli e dettagli;
5. nessun cambiamento improvviso della qualità grafica;
6. zoom preciso e ancorato alla posizione del cursore;
7. nessuna perdita di precisione geometrica;
8. prestazioni ottenute attraverso l'efficienza del motore grafico, non
   attraverso il deterioramento temporaneo della rappresentazione.

Ne segue che i quattro meccanismi di navigazione descritti in DF-5
(disegno riusato e ingrandito, antialiasing spento, elementi scartati
sul disegno riusato, campiture sospese) vanno sostituiti, non attenuati,
mantenendo la velocità di zoom e pan sui DXF grandi ottenuta il 20
novembre (misure prima e dopo).

## 5. Test

### 5.1 Equivalenza (per ogni fase)

- **E1. Anteprima = risultato.** Per ogni scenario dei banchi e ogni
  comando (Sposta, Ruota, Scala, Specchia, Offset, Copia, Duplica,
  maniglie, spingi/tira), a più fotogrammi:
  - il disegno mostrato (fondo + *T*) è uguale, primitiva per
    primitiva, alla pianta intera del modello con la modifica;
  - si usa il disegno canonico di P-7 A;
  - le coordinate sono confrontate esattamente; una tolleranza di 1e-9 m
    è ammessa solo per M1, dove la trasformazione è applicata in un
    altro ordine.
- **E2. Conferma.** Dopo il clic il modello è identico, elemento per
  elemento, a quello del percorso di oggi. Annulla e Ripeti danno gli
  stessi modelli.
- **E3. Dipendenze BIM.**
  - Muro spostato con vicini collegati a L, T e croce: incroci, strati e
    risvolti identici.
  - Porte e finestre seguono il loro muro.
  - Quote associate, etichette e aree delle stanze sono identiche, alla
    conferma e in ogni fotogramma.
- **E4. Marche** numerate per posizione: le stesse del percorso di oggi.
- **E5. Viste.** Sezione, prospetto e 3D alla conferma identici al
  percorso di oggi.

### 5.2 Snap

- **S1. Punto mostrato = punto acquisito**, con fotogrammi lenti
  simulati: pressione e rilascio nello stesso fotogramma e in fotogrammi
  diversi.
- **S2. Nessun riferimento obsoleto.** In ogni fotogramma, nessun punto
  degli snap viene da una posizione di un elemento di *T* diversa da
  quella attuale.
- **S3. Stesso punto agganciato** del percorso di oggi, fotogramma per
  fotogramma. Fanno eccezione i punti dei muri che seguono, dove il
  percorso di oggi è sbagliato (se B-0 lo conferma).
- **S4. F3 durante il comando**, OSNAP spento e riacceso, in 2D e 3D.

### 5.3 Antiregressione

- **R1.** Esc in ogni fase di ogni comando: il progetto resta quello di
  prima; elenco di annullamento invariato.
- **R2.** Annulla e Ripeti dopo la conferma: un passo; dopo più comandi
  di fila: un passo ciascuno.
- **R3.** Inserimento numerico, Shift, X/Y/Z, Ctrl, Ortho, passo, punto
  di partenza: stessi punti e stessi risultati del percorso di oggi.
- **R4.** Ripetizione dei comandi (Invio, clic destro) e finestre con
  Salva/Annulla: i test esistenti passano.
- **R5.** Cambio di vista durante il comando: pianta → 3D → pianta, in
  ogni fase.
- **R6.** Nessuna modifica prima della conferma: durante il comando la
  revisione del modello e l'elenco di annullamento sono invariati, e il
  file salvato (anche dal salvataggio automatico) è il progetto di
  prima.
- **R7.** Tutti i test esistenti, compresi quelli di P-1…P-5, W-1…W-3,
  A1 e A2; tutti i banchi prima e dopo; nessun banco peggiorato oltre la
  variazione della macchina.
- **R8.** Menu, sottomenu, finestre e pannelli: test delle pagine dei
  menu, e prova con Xvfb.

### 5.4 Guasti intenzionali

Per provare che i test sopra intercettano davvero i guasti:
- un vicino dimenticato in *T*;
- un'eccezione di M1 ignorata (testo specchiato);
- il fondo non rifatto dopo un cambio di livello;
- *T* calcolato sul modello vecchio dopo un Annulla;
- uno snap fermo con dentro un muro che segue;
- il clic acquisito alla posizione del fotogramma invece che a quella
  del segno.

## 6. Rischi

| Rischio | Come si contiene |
|---|---|
| Un vicino che dipende da *M* non è in *T*: il fondo mostra un incrocio vecchio | test E1 ed E3, guasto "vicino dimenticato"; nel dubbio *T* più grande; M3 se *T* supera una soglia |
| Disegno di *T* diverso da quello della pianta intera (ordine di disegno, campiture sovrapposte, pulizia) | stessa pipeline, test E1 primitiva per primitiva; nessuna "versione semplificata" |
| Trasformazione non equivalente (testi, motivi, tratteggi) | funzione per tipo che decide; nel dubbio M2 o M3 |
| Snap obsoleti o mancanti | snap fermi senza *T*, snap mobili per *D*, test S2 e guasto apposito |
| Il clic acquisisce un punto diverso da quello mostrato (DF-1) | diagnosi prima di tutto (B-0), test S1 |
| Proprietà e colonna di sinistra non aggiornate durante il comando | decisione D2 |
| Copia del modello di anteprima troppo costosa (B-1) | misura in B-1; se serve, B-1 e B-2 insieme per i casi M1 |
| Conferma lenta nei progetti grandi (una ricostruzione completa, come oggi) | A3 e A4; P-6 (non autorizzato) |
| Due percorsi da mantenere | interruttore, test di equivalenza permanenti, M3 come riferimento |
| GPU vera diversa da quella emulata (B-4, B-5) | prove sul PC dell'utente; la validazione degli shader non basta; OpenGL compreso |
| Regressioni in aree delicate (annullamento, ripetizione dei comandi, mouse e tastiera) | test fissati in B-0 prima di toccare il codice; test esistenti mai indeboliti |

## 7. Dipendenze

- **P-1** (indice dei riferimenti): serve per *D*.
- **P-2** (snap con esclusione) e **P-5** (OSNAP spento): restano validi.
  La fase B-S estende l'esclusione a tutto *T*.
- **P-3** (niente aggiornamenti a mouse fermo): il percorso M3 resta
  quello di P-3, ed è il riferimento nei test.
- **W-1…W-3, A1, A2**: invariati; i loro test e banchi fanno parte di R7.
- **A3** (indice spaziale per livello): serve a B-3. Conviene
  autorizzarlo prima o insieme a B-3.
- **P-6** (pianta ricostruita solo per gli elementi cambiati, anche alla
  conferma): non autorizzato e non avviato in questa forma; il 7 dicembre
  l'utente ha autorizzato una P-6 diversa, sull'immediatezza tra cursore
  e grafica ([p6-risultati.md](p6-risultati.md)). B-3 ne costruisce il
  meccanismo (ricostruzione locale), ma P-6 resta un intervento a parte.
  Il 6 dicembre l'utente ha assegnato a P-6 anche **OS-2** (la pianta
  mostra l'anteprima con un fotogramma di ritardo).

## 8. Decisioni

| | Decisione | Proposta |
|---|---|---|
| **D1** | DF-1 (due clic per lo Snap) prima di tutto, dentro B-0 | **Sì**: riguarda la precisione e la fase B cambia proprio il percorso del clic. Aggiunge dati al rapporto di diagnostica (formato 6) |
| **D2** | Proprietà durante il comando: (a) dall'anteprima, (b) aggiornate alla conferma | (b) all'inizio, più semplice e sicura; (a) in seguito se serve |
| **D3** | Sezioni, prospetti e viste 3D software durante il comando: alla conferma, o a frequenza ridotta | alla conferma: oggi si rifanno a ogni revisione in sottofondo, con costo e ritardo |
| **D4** | Snap 3D con OSNAP acceso: (a) dentro la fase B, dopo B-1; (b) variante anticipata sull'architettura di oggi | (a): una sola soluzione, senza lavoro da buttare. (b) solo se il costo di 49 ms disturba subito |
| **D5** | Interruttore "anteprima classica": visibile nelle impostazioni di diagnostica | sì, spento per default dopo il collaudo di ogni fase |
| **D6** | Punti dei muri che seguono (*D*) durante il comando: agganciabili nella posizione attuale, o esclusi | agganciabili nella posizione attuale, se B-0 conferma che il costo è piccolo; altrimenti esclusi. Mai nella posizione iniziale |
| **D7** | DF-2, salvataggio automatico durante Sposta e simili (confermato da una sonda: salva la posizione provvisoria): correggerlo subito come difetto di integrità, o lasciarlo risolvere da B-1 | correggerlo subito, con un test, prima di B-1: è una correzione piccola e B-1 richiede tempo |
| **D8** | Ordine e autorizzazioni | una fase alla volta: B-0, poi B-1, poi le altre dopo le misure |

### 8.1 Decisioni dell'utente (5 dicembre 2026)

L'utente ha approvato l'impostazione generale del piano. Le decisioni,
con le sue precisazioni, valgono su quanto scritto sopra.

| | Decisione | Precisazioni dell'utente |
|---|---|---|
| **D1** | Approvata: diagnosi di DF-1 dentro B-0 | Il punto Snap visualizzato e quello acquisito devono essere coerenti; il primo clic valido deve bastare anche nei progetti complessi. Verificare la sequenza degli eventi del mouse, la posizione del cursore al clic, il punto Snap visualizzato, quello calcolato e quello acquisito. L'ipotesi H1 non va considerata dimostrata prima di averla verificata. Una correzione va presentata prima di implementarla |
| **D2** | Approvata con precisazione: proprietà definitive aggiornate alla conferma | Le informazioni dinamiche del comando (distanza, angolo, lunghezza, coordinate, valori dimensionali) restano disponibili e aggiornate durante il comando. Non ridurre il controllo dell'utente |
| **D3** | Approvata: sezioni e prospetti aggiornati alla conferma quando sono viste secondarie | Se il comando corre in una sezione o in un prospetto, la sua anteprima lì deve essere corretta e reattiva |
| **D4** | Approvata: snap 3D con OSNAP acceso dentro l'architettura della fase B | Nessun congelamento di riferimenti obsoleti |
| **D5** | Approvata: interruttore "anteprima classica" nelle impostazioni di diagnostica, temporaneo | Non mantenere due motori di modifica in parallelo: alla fine della fase B si valuta la rimozione del percorso vecchio |
| **D6** | Approvata con precisazione | I muri che si allungano si mostrano nella posizione e geometria attuali. Dove le regole del comando ne consentono l'aggancio, gli snap corrispondono alla geometria provvisoria attuale; dove vanno esclusi, lo sono correttamente. Mai riferimenti alla posizione iniziale. Conservare le regole di aggancio di ogni comando |
| **D7** | Approvata: DF-2 corretto prima di B-1, commit separato, test che fallisce prima e passa dopo | La copia automatica contiene solo lo stato confermato. Verificare anche il recupero della copia durante e dopo un comando annullato o confermato |
| **D8** | Approvata: una fase alla volta, nell'ordine B-0, B-1, B-S, B-2, B-3, B-4, B-5 | Cambi di ordine solo per necessità tecniche motivate, sottoposte prima all'utente. Architettura comune a CAD e BIM, 2D e 3D, non per sole linee o solo Sposta. Precisione, integrità, qualità della rappresentazione e affidabilità dei comandi vengono prima delle prestazioni. Ogni fase con test di equivalenza e antiregressione, misure confrontabili e ripristino indipendente |

Conseguenze sul piano:
- **Interruttore (D5).** Nasce con B-1, il primo momento in cui esistono
  due percorsi da confrontare. In B-0 non c'è nulla da commutare.
- **Informazioni dinamiche (D2).** Le letture del comando (distanza,
  angolo, lunghezza, coordinate) diventano parte dei test di riferimento
  di B-0 (R3): devono restare identiche in ogni fase.

## 9. Criteri di collaudo sul PC dell'utente (per ogni fase)

- Stesso progetto dei rapporti del 5/12 (casa + 10.000 linee) e un
  progetto BIM con muri collegati, aperture, stanze e quote.
- Sposta, Ruota, Specchia e Copia: con pochi elementi e con tutti;
  OSNAP acceso e spento; vista 3D aperta e chiusa.
- Maniglie in pianta e in 3D; spingi/tira.
- Durante ogni comando:
  - F3;
  - Shift, X/Y/Z, numero da tastiera, Ctrl;
  - Esc;
  - cursore portato da una vista all'altra.

  Dopo la conferma: Annulla e Ripeti.
- Il punto agganciato al clic è quello mostrato; nessun clic perso.
- Il rapporto di diagnostica mostra:
  - pianta ricostruita assente durante il trascinamento (dalla fase che
    la toglie);
  - modifica del modello assente (da B-1);
  - snap 3D senza ricostruzioni (da B-S).
- Menu, sottomenu, menu contestuali, finestre e pannelli come prima.
- Salvataggio e riapertura: il progetto è quello confermato.
