# P-7: anteprima grafica separata dalla modifica del modello (piano, non implementato)

Stato: **proposta da approvare**. Nessuna riga di P-7 è nel programma.
Questo documento contiene:
- l'analisi del costo che resta oltre i 10.000 elementi;
- il progetto tecnico;
- le fasi, i rischi, le dipendenze e i test di equivalenza;
- i benefici attesi.

Le misure sono di questa macchina di sviluppo (Linux, solo CPU, profilo
`fast`, finestra 3840 × 2160 al 150%). Sul PC dell'utente i valori
assoluti cambiano, ma le proporzioni tra le parti di solito restano.

## 1. Dove va il tempo oggi (dopo P-3, W-1, W-2, W-3)

Sposta, mouse in movimento, mediana per fotogramma. Fonte:
[misure-grezze/dopo-w1-20c6e80.txt](misure-grezze/dopo-w1-20c6e80.txt)
(le sezioni non cambiano con W-2 e W-3, salvo i pannelli web).

| Scenario | Totale | Pianta ricostruita | Vista 2D (disegno) | Modifica del modello | Tassellazione | Colonna destra | Pannelli web | Ricerca snap |
|---|---|---|---|---|---|---|---|---|
| 1 linea su casa + 10.000 | 168 ms | 152 ms | 10,5 ms | 0,1 ms | 2,4 ms | 1,0 ms | 1,0 ms¹ | 1,5 ms |
| 1000 linee su 10.000 | 188 ms | 168 ms | 15,0 ms | 2,9 ms | 2,2 ms | 1,3 ms | 1,0 ms¹ | 1,7 ms |
| 10.000 linee su 10.000 | 214 ms | 158 ms | 45,3 ms | 27,7 ms | 2,4 ms | 3,4 ms | 1,7 ms¹ | 1,7 ms |
| 1 muro, casa (640 elementi) | 31 ms | 20 ms | 3,8 ms | 0,1 ms | 0,9 ms | 3,1 ms | 0,4 ms¹ | 0,5 ms |
| Progetto grande BIM (3.760), 1 muro | 10,7 s | 10,5 s | 81 ms | 4,5 ms | 8,7 ms | 47 ms | 47 ms² | 4,7 ms |

¹ dopo W-2. ² misura prima di W-1 (3cf1a28).

Le sezioni si sovrappongono in parte: "Vista 2D" comprende il disegno
delle linee, non la pianta ricostruita. Le cifre servono a capire le
proporzioni, non a fare somme esatte.

**Conclusione 1.** Oltre i 10.000 elementi quasi tutto il tempo è la
**pianta ricostruita da zero a ogni revisione del modello**: 150-170 ms
su 170-215 ms, e 10,5 s su 10,7 s nel progetto BIM grande. È lavoro
che dipende dalla grandezza del progetto, non da cosa si sposta: muovere
1 linea costa quanto muoverne 1000.

**Conclusione 2.** Il resto cresce col numero di elementi spostati:
- disegno della vista 2D: da 10 a 45 ms;
- modifica del modello: da 0,1 a 28 ms con 10.000 selezionati, perché
  ogni fotogramma sostituisce 10.000 elementi.

## 2. La pianta cresce più che in proporzione

Prova isolata
([misure-grezze/p7-crescita-della-pianta.txt](misure-grezze/p7-crescita-della-pianta.txt)),
una costruzione della pianta del piano terra:

| Progetto | Elementi | Muri | Pianta |
|---|---|---|---|
| BIM, 1 copia | 770 | 39 | 59 ms |
| BIM, 2 copie | 900 | 53 | 120 ms |
| BIM, 4 copie | 1.160 | 81 | 323 ms |
| BIM, 8 copie | 1.680 | 137 | 1.132 ms |
| BIM, 16 copie | 2.720 | 249 | 4.329 ms |
| BIM, 24 copie | 3.760 | 361 | 10.635 ms |
| Casa + 0 linee | 640 | — | 20 ms |
| Casa + 5.000 linee | 5.640 | — | 64 ms |
| Casa + 10.000 linee | 10.640 | — | 174 ms |
| Casa + 20.000 linee | 20.640 | — | 963 ms |

Raddoppiando il progetto BIM il tempo si moltiplica per circa 3,8.
Passando da 10.000 a 20.000 linee si moltiplica per 5,5. È il segno di
calcoli che confrontano ogni elemento con ogni altro, come quello
trovato e corretto in W-1.

**Dove** (profilo callgrind di una costruzione;
[misure-grezze/p7-profilo-pianta-bim4.txt](misure-grezze/p7-profilo-pianta-bim4.txt),
[misure-grezze/p7-profilo-pianta-lines10000.txt](misure-grezze/p7-profilo-pianta-lines10000.txt)):

| Progetto | Punto | Quota del tempo | Cosa succede |
|---|---|---|---|
| BIM, 4 copie | `objects::base_z_of` → `ceiling_at` → `room::ceiling_over` → `room::enclosed` / `slab::room_in_lines` | ~42% | ogni oggetto appeso al soffitto ricalcola la forma delle stanze del livello, una volta per oggetto |
| BIM, 4 copie | `plan::clean_up_pieces` | ~32% | pulizia degli incroci tra i pezzi di muro |
| BIM, 4 copie | `slab::split` | ~29% | divisione dei solai |
| BIM, 4 copie | `scene::shared_scene` | ~25% | scena 3D costruita per la revisione, usata anche dalla pianta |
| Casa + 10.000 linee | `annotate::annotations` → `styles::active_pack` → `StylePack::from_json` | ~25% | il pacchetto di stili viene riletto dal suo testo JSON a ogni annotazione |
| Casa + 10.000 linee | `scene::shared_scene` (booleane CSG) | ~21% | come sopra |

Le quote si sovrappongono: una funzione comprende quelle che chiama.

**Conseguenza per P-7.** P-7 costruisce la pianta "di fondo" una volta,
all'inizio del trascinamento. Se costruirla costa 10 s, il trascinamento
partirebbe dopo 10 s. Per questo le correzioni della crescita (sezione 4,
fase A) vengono **prima** di P-7: senza, P-7 renderebbe fluido il
trascinamento ma lento il suo inizio.

## 3. Il progetto tecnico

### 3.1 L'idea

Oggi, a ogni fotogramma di un trascinamento:
1. la modifica provvisoria cambia il modello (`LiveEdit`: toglie il
   passo precedente e ne crea uno nuovo);
2. il modello ha una nuova revisione;
3. la pianta si ricostruisce tutta (`view_drawing_with`);
4. si disegna tutta.

Con P-7, durante il trascinamento:
1. **il modello non cambia.** Cambia solo l'anteprima, cioè la
   trasformazione corrente: spostamento, rotazione, specchio, copia,
   maniglia;
2. all'inizio del trascinamento la vista si divide in due:
   - **fondo**: il disegno di tutto ciò che il trascinamento non tocca,
     costruito una volta;
   - **insieme toccato** *T*: ciò che si sposta e ciò il cui disegno
     dipende da ciò che si sposta;
3. ogni fotogramma si ridisegna solo *T*, con la trasformazione
   corrente, sopra il fondo;
4. al clic (o Invio) la modifica entra nel modello **una volta**, come
   oggi alla fine: una transazione, un passo di annullamento.

Così il costo di un fotogramma dipende da *T*, non dalla grandezza del
progetto.

### 3.2 L'insieme toccato

*T* = *M* ∪ *D*:
- *M* sono gli elementi spostati;
- *D* sono quelli il cui disegno cambia quando *M* si muove.

*D* si calcola all'inizio del trascinamento, con meccanismi già
presenti:
- muri collegati che seguono (`joins::follow`, già usato da `LiveEdit`);
- elementi ospitati (porte e finestre nei muri spostati) e tutto ciò
  che si riferisce a *M*: quote associate, etichette, stanze delimitate.
  Si trovano con l'indice dei riferimenti inversi di P-1
  (`Model::dependents`);
- vicini geometrici il cui disegno si pulisce o si taglia con *M*: muri
  che toccano i muri spostati (pulizia degli incroci), solai divisi dai
  muri, stanze racchiuse. Per trovarli serve un indice spaziale per
  livello (fase B1). Senza indice, la ricerca su tutto il modello fatta
  una volta all'inizio è comunque accettabile;
- marche numerate per posizione ("in senso orario"): se una regola le
  usa e *M* ne contiene, gli elementi di quella classe e di quel livello
  entrano in *D*.

Se *D* risulta "tutto" (per esempio un livello spostato) si usa il
percorso di oggi, senza P-7.

### 3.3 Due modi di ridisegnare *T*

1. **Trasformazione delle primitive** (elementi CAD: linee, polilinee,
   archi, testi, quote libere, campiture). Il disegno dell'elemento
   trasformato è il disegno dell'elemento, trasformato. Ogni fotogramma
   basta applicare la trasformazione alle primitive già pronte. Vale
   solo se è vero per quel tipo e quella trasformazione. Eccezioni da
   gestire:
   - testi che restano leggibili dopo una rotazione o uno specchio;
   - motivi di campitura ancorati all'origine;
   - tipi di linea con trattini ancorati all'inizio.
   Ogni eccezione la decide una funzione per tipo di elemento, e nel
   dubbio si usa il modo 2.
2. **Ricostruzione locale** (BIM: muri, solai, aperture, stanze). Si
   ricostruisce il disegno di *T* con la stessa pipeline della pianta
   (`plan_view_with`), su un modello "locale": gli elementi di *T*
   trasformati, più un contesto di sola lettura (i vicini che ne
   influenzano il disegno). Serve che la pipeline sappia disegnare un
   sottoinsieme e dire quali primitive appartengono a quale elemento.
   È il lavoro principale di P-7.

### 3.4 Le altre viste

- **Sezioni, prospetti, viste 3D software:** oggi si rifanno su un
  thread di lavoro a ogni revisione. Con P-7 non ci sono revisioni
  durante il trascinamento: si aggiornano alla fine, oppure, se si
  vuole, con l'anteprima a frequenza ridotta, sul thread di lavoro.
- **3D su GPU:** le mesh di *M* si spostano con una trasformazione,
  senza ricostruire la scena. I muri che seguono richiedono la mesh
  ricostruita solo per loro.

### 3.5 Cosa resta uguale

- **Snap.** Gli elementi spostati sono già esclusi dagli snap (P-2): il
  modello fermo durante il trascinamento non cambia nulla.
- **Annulla, Ripeti, Esc.** Il modello non cambia fino al clic: Esc non
  deve togliere nulla, e Annulla dopo il clic toglie un solo passo, come
  oggi.
- **Inserimento numerico, Shift, assi, Ctrl.** Cambiano la
  trasformazione, come oggi.
- **Quote temporanee e letture** (lunghezze, angoli): si calcolano dalla
  trasformazione, come oggi.
- **Proprietà e colonna di sinistra.** Mostrano il modello, che non
  cambia fino al clic. Oggi, durante il trascinamento, le proprietà
  mostrano i valori provvisori: con P-7 vanno calcolate
  dall'anteprima, oppure si accetta che si aggiornino al clic. È una
  scelta da fare con l'utente.

## 4. Fasi

Ogni fase ha il suo commit, le sue misure prima e dopo e i suoi test. Ci
si può fermare dopo ognuna.

**Fase A: crescite più che proporzionali** (prerequisito; ogni punto è
un intervento a sé, da autorizzare):
- A1. Forme delle stanze calcolate una volta per livello e revisione,
  non una volta per oggetto (`base_z_of`/`ceiling_over`). È lo stesso
  tipo di correzione di W-1.
- A2. Pacchetto di stili letto una volta per revisione, non a ogni
  annotazione (`active_pack`).
- A3. Pulizia degli incroci dei muri (`clean_up_pieces`) e divisione dei
  solai (`slab::split`) limitate ai pezzi vicini, con un indice
  spaziale.
- A4. Verificare se la pianta ha davvero bisogno della scena 3D intera
  (`shared_scene`) o solo di una parte.
- Beneficio atteso: il progetto BIM grande da 10,6 s per costruzione a
  centinaia di ms (da misurare). La casa con 10.000 linee da circa 170 ms
  a 60-100 ms. Vale per tutto, non solo per i trascinamenti: aprire una
  vista, cambiare livello, annullare.
- Test: disegno identico a prima, primitiva per primitiva, su tutti i
  progetti campione e sui progetti dei banchi.

**Fase B0: strumenti** (nessun cambiamento visibile):
- ogni primitiva del disegno porta l'id dell'elemento che l'ha prodotta
  (verificare quanto c'è già per la selezione col clic);
- confronto canonico di due disegni (primitive ordinate, tolleranza
  1e-9 m);
- calcolo di *T* e suo test: per ogni elemento fuori da *T*, il disegno
  con e senza lo spostamento è identico.

**Fase B1: CAD, trasformazione delle primitive, modello fermo.** Solo
quando *T* contiene soltanto elementi CAD con trasformazione sicura;
altrimenti percorso di oggi. Toglie, per questi casi, la pianta
ricostruita e la modifica del modello a ogni fotogramma.
- Beneficio atteso con la casa + 10.000 linee: da circa 170 ms a 20-30
  ms spostando fino a 1000 linee (resta il disegno della vista 2D);
  circa 60 ms spostandole tutte e 10.000.

**Fase B2: BIM, ricostruzione locale.** Muri con giunzioni, aperture,
stanze, solai. La parte più delicata: il disegno di *T* deve essere
identico a quello della pianta intera.
- Beneficio atteso: spostare un muro nel progetto BIM grande costerebbe
  quanto spostarlo nella casa piccola (decine di ms), purché la fase A
  abbia reso accettabile la costruzione iniziale.

**Fase B3: altre viste.** 3D su GPU con la trasformazione delle mesh;
sezioni e prospetti aggiornati alla fine o a frequenza ridotta.

**Fase B4: disegno della vista 2D** (il costo che resta: 10-45 ms con
10.000 linee). Il fondo disegnato una volta in una texture o in mesh
pronte sulla GPU, ridisegnato solo con zoom e pan; ogni fotogramma solo
*T*. Può essere un intervento separato (vedi la nota su P-5 e P-6 nella
sezione 7).

**Interruttore.** Un'impostazione di diagnostica ("anteprima classica")
riporta al percorso di oggi, per confrontare sul PC dell'utente e per
avere un'uscita sicura.

## 5. Test di equivalenza (per ogni fase B)

1. **Anteprima = modello modificato.** Per ogni scenario dei banchi
   (linee, polilinee, muri semplici, multistrato, con porte e finestre,
   gruppi misti BIM, casa + 10.000 linee, progetto grande) e per ogni
   trasformazione (sposta, ruota, scala, specchia, copia, maniglia), a
   più fotogrammi: fondo + disegno di *T* ==
   `view_drawing_with`(modello con la modifica applicata), primitiva
   per primitiva. Si usa lo stesso interruttore di test di P-3
   (`ALWAYS_UPDATE`): il percorso vecchio fa da riferimento.
2. **Fine.** Dopo il clic il modello è identico, elemento per elemento,
   a quello del percorso vecchio. Annulla e Ripeti danno gli stessi
   modelli. Esc restituisce il progetto.
3. **Snap.** Stessi punti agganciati, fotogramma per fotogramma.
4. **Giunzioni.** Muro spostato con vicini collegati, a L, a T e a
   croce: il disegno degli incroci è identico.
5. **Marche.** Numerazione oraria con muri e porte spostati: le
   etichette sono le stesse del percorso vecchio.
6. **Viste.** Sezione e 3D alla fine identiche al percorso vecchio.
7. **Guasti intenzionali**, come per P-3 e W-1:
   - un vicino dimenticato in *T*;
   - un'eccezione della trasformazione ignorata (testo specchiato);
   - il fondo non rifatto dopo un cambio di livello;
   - *T* calcolato sul modello vecchio dopo un Annulla.

## 6. Rischi

| Rischio | Come si contiene |
|---|---|
| Un vicino che dipende da *M* non è in *T*: il fondo mostra un incrocio vecchio | test 4 e guasto "vicino dimenticato"; nel dubbio *T* più grande; percorso vecchio se *T* supera una soglia |
| Disegno di *T* diverso da quello della pianta intera (ordine di disegno, campiture sovrapposte, pulizia) | stessa pipeline e test 1 primitiva per primitiva; nessuna "versione semplificata" |
| Trasformazione non equivalente (testi, motivi, tratteggi) | funzione per tipo che decide; nel dubbio ricostruzione locale |
| Proprietà, colonna di sinistra e marche non si aggiornano durante il trascinamento | scelta esplicita con l'utente (sezione 3.5) |
| Inizio del trascinamento lento nei progetti grandi (fondo da costruire) | fase A prima; in seguito, fondo costruito sul thread di lavoro mentre i primi fotogrammi usano il percorso vecchio |
| Più codice e due percorsi da mantenere | interruttore, test di equivalenza permanenti, percorso vecchio come riferimento nei test |
| GPU vera diversa da quella simulata (fase B4) | prove sul PC dell'utente; la validazione degli shader non basta |

## 7. Dipendenze e rapporto con gli altri interventi

- P-1 (indice dei riferimenti) serve per *D*.
- P-2 (snap con esclusione) resta valido: il modello fermo non lo
  cambia.
- P-3 (anteprima non rifatta a mouse fermo) resta il percorso di
  riferimento nei test e il percorso di riserva.
- W-1 e W-2: la colonna non si rifà durante il trascinamento anche oggi
  (revisione dell'elenco). Con P-7 non ci sono proprio revisioni.
- P-5 e P-6: non implementati, come richiesto. Nel piano generale
  ([analisi.md](analisi.md), sezione 8):
  - P-5 è O-4, l'anteprima in 3D sulla GPU: coincide con la fase B3;
  - P-6 è O-5, la pianta ricostruita solo per gli elementi cambiati e i
    loro vicini: è lo stesso meccanismo della fase B2 (ricostruzione
    locale di *T*), applicato anche alla conferma.
  Conviene quindi decidere insieme P-5, P-6 e P-7. L'ordine che propongo
  è: fase A, poi B0-B1, poi B2 (che realizza anche P-6), poi B3 (che
  realizza P-5).

## 8. Benefici attesi, in sintesi

| Caso | Oggi | Dopo la fase A | Dopo B1 (CAD) | Dopo B2 (BIM) |
|---|---|---|---|---|
| 1-1000 linee su 10.000 | 168-188 ms | 80-120 ms (stima) | 20-30 ms (stima) | — |
| 10.000 linee su 10.000 | 214 ms | 120-160 ms (stima) | circa 60 ms (stima) | — |
| 1 muro, casa | 31 ms | 25-30 ms (stima) | — | 10-15 ms (stima) |
| 1 muro, progetto BIM grande | 10,7 s | centinaia di ms (stima) | — | decine di ms (stima) |

Le stime vanno verificate con le misure di ogni fase. Non sono promesse.

## 9. Cosa chiedo per procedere

1. Autorizzazione per la fase A (A1-A4), un intervento alla volta:
   corregge crescite più che proporzionali. È a basso rischio, perché
   il disegno deve restare identico, ed è utile a tutto il programma.
2. Decisione sulle proprietà durante il trascinamento (sezione 3.5).
3. Dopo la fase A, autorizzazione per B0 e B1. B2-B4 si decidono dopo
   le misure di B1.
