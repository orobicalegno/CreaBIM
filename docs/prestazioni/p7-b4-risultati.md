# P-7 fase B-4: trasformazione dinamica 3D

Autorizzata il 6 dicembre 2026, dopo il collaudo positivo di B-3. Piano:
[p7-piano.md](p7-piano.md), sezione B-4.

## 1. Che cosa cambia

**Prima.** Durante Sposta, Ruota, Scala, una maniglia (e gli altri
comandi che mostrano un'anteprima) la vista 3D a ogni movimento:
- ricostruiva in sottofondo l'intera scena 3D del progetto (in BIM 24
  circa mezzo secondo);
- quando la scena nuova arrivava, la copiava, rifaceva tutti i vertici e
  li mandava tutti alla scheda grafica (93 MB in BIM 24), sul filo che
  disegna la finestra: 130 ms circa, durante i quali la finestra era
  ferma.

**Ora.** La vista 3D tiene sulla scheda grafica i dati del progetto
confermato (il *fondo*), e a ogni movimento:
1. trova gli elementi che la modifica può toccare (*T*): quelli cambiati,
   quelli che dipendono da loro, quelli in cui stanno (il muro di una
   finestra), quelli vicini prima e dopo lo spostamento, chi li taglia o
   è tagliato da loro, i muri, solai e tetti che si uniscono a quelli di
   *T*, gli oggetti appesi ai controsoffitti e ai solai di *T*;
2. ricostruisce solo *T*, con le stesse funzioni della scena intera
   (giunzioni, stratigrafie, aperture, tagli compresi);
3. prima di usarli, controlla che *T* ricostruito com'era prima del
   comando dia esattamente, bit per bit, i pezzi del fondo: se no (vuol
   dire che a *T* manca qualcosa da cui dipende), rifà tutto come prima;
4. manda alla scheda grafica solo i pezzi di *T*; la scheda disegna i
   pezzi del fondo e quelli nuovi nell'ordine originale della scena.

I passi 1-3 girano su un filo di lavoro separato, come già la scena
intera: la finestra non aspetta mai. Se il cursore si muove più in
fretta del calcolo, la vista 3D mostra l'ultimo risultato pronto, che è
sempre lo stato esatto di una posizione reale dell'anteprima (mai un
miscuglio), e appena il cursore si ferma mostra quella finale.

Restano uguali, perché sono gli stessi pezzi fatti dalle stesse funzioni:
- materiali, colori, trasparenze, legno della Maquette;
- tutti gli stili (Ombreggiato, con spigoli, Linee nascoste, Fil di
  ferro, White Model, Maquette) e la vista a raggi X;
- le giunzioni nascoste tra facce uguali (White Model, Maquette), cercate
  tra i pezzi nuovi e quelli vicini;
- ombre e occlusione: le mappe della luce si rifanno a ogni
  aggiornamento, come prima, con la scatola del modello aggiornata;
- gli Snap 3D: la scena che leggono è quella mostrata, aggiornata;
- la griglia, gli assi, il piano di lavoro, la pianta mostrata in 3D.

**Quando si rifà tutto come prima** (con il motivo scritto nella
diagnostica, sezione "3d whole: …"):
- un elemento aggiunto o tolto: copie con Ctrl, Specchia e Offset che
  lasciano l'originale, copie che seguono il cursore;
- *T* più grande di metà scena (tipico nella casa d'esempio: un muro
  tocca quasi tutto; in un progetto grande non succede);
- il controllo del passo 3 non riuscito;
- elementi nascosti o mostrati durante il comando, una griglia cambiata;
- casse di ritaglio attive o "Colori di ciò che è nascosto" acceso (quei
  disegni guardano l'intera scena).

Dopo la conferma, Annulla e Ripeti, la vista si rifà intera una volta
(come prima) e diventa il fondo del comando successivo. Con Esc torna
subito il fondo, senza ricalcoli; quanto il filo di lavoro stava ancora
calcolando per l'anteprima abbandonata viene scartato.

**Non fatto in B-4:** l'aggiornamento di sezioni e prospetti secondari
solo alla conferma (decisione D3). Oggi si comportano come prima: si
ricostruiscono in sottofondo. Lo lascio a una decisione separata, per
non allargare questa fase.

### Interruttore

Nel pannello di diagnostica: **"Trasformazione 3D locale (B-4)"**. Spento,
la vista 3D si comporta esattamente come prima di B-4. Il suo stato è
scritto anche nei rapporti di diagnostica.

## 2. Che cosa i test hanno trovato strada facendo

- **Contorno delle stanze con un vertice di partenza casuale.** Il
  contorno delle stanze (e quindi i controsoffitti) partiva da un vertice
  diverso ogni volta che veniva ricalcolato: stesso disegno, ma dati non
  identici. Il controllo bit per bit lo ha trovato. Corretto in un commit
  a parte (bdc9489), con un test che fallisce senza la correzione.
- **Finestre e porte senza il loro muro in *T*.** Aggiunta la regola
  "gli elementi in cui sta".
- **Cavedio spostato (elemento che taglia ma non si vede).** Il suo
  ingombro ora conta nella ricerca dei vicini.
- **Lampade a sospensione e rilevatori di fumo.** Si appendono al
  controsoffitto o al solaio che hanno sopra, senza un riferimento:
  aggiunta la regola degli oggetti appesi.
- **Calcolo sul filo della finestra.** La prima versione faceva i passi
  1-3 sul filo che disegna la finestra. Mandava 13 volte meno dati alla
  scheda grafica, ma il filo della finestra restava occupato circa
  quanto prima, e a ogni movimento invece che ogni mezzo secondo:
  sarebbe stata una regressione di fluidità. Spostato il calcolo su un
  filo di lavoro (punto 1).

## 3. Test

Il confronto è sempre con quello che disegnava il programma prima di
B-4, ricavato da zero per il modello mostrato: la scena intera costruita
da capo e il vecchio ciclo che la trasformava in triangoli e linee (una
copia esatta del codice sostituito, tenuta nei test). Si confrontano,
vertice per vertice e bit per bit, nell'ordine in cui la scheda grafica
li disegna: triangoli opachi, trasparenti, linee, linee sopra tutto,
scatola del modello, e la scena letta dagli Snap 3D.

Test nuovi (`crates/creabim-app/src/p7b4_tests.rs`, e in
`crates/creabim-geom/src/scene_compose.rs`):
- **ogni elemento spostato da solo** (casa d'esempio: 226 elementi;
  casa multistrato: 28; due spostamenti diversi): la scena ricomposta è
  la scena intera, e nessuno viene rifiutato;
- **il nuovo assemblaggio uguale al vecchio**, in tutti e sei gli stili,
  con raggi X, con un tipo evidenziato, con e senza giunzioni;
- **ogni fotogramma** di Sposta, Ruota, Scala, Specchia, Offset su un
  muro della casa, uno della casa multistrato, un gruppo misto e una
  linea, con conferma, Annulla, Ripeti ed Esc;
- **ogni stile**, con raggi X, giunzioni, pianta mostrata in 3D, un tipo
  evidenziato ed elementi nascosti;
- **maniglia** di un muro e **copie con Ctrl**;
- **progetto BIM** (casa + due copie del piano terra), come gira il
  programma;
- **con il filo di lavoro vero**: il cursore più veloce del calcolo, Esc
  mentre il calcolo è in corso, un secondo comando subito dopo; ogni
  stato mostrato è quello esatto di un modello mostrato dallo stesso
  comando;
- **interruttore spento**: ogni fotogramma rifatto intero, come prima.

Restano verdi tutti i test di B-0, B-1, B-S (Snap, anche 3D), B-2, B-3 e
l'intera suite, oltre a `cargo fmt --check`, `cargo clippy` e i test dei
menu web.

### Prove inverse

Ho introdotto di proposito un errore alla volta e rilanciato i test.
Registro completo in
[misure-grezze/p7-b4-prove-inverse.txt](misure-grezze/p7-b4-prove-inverse.txt).

| Errore introdotto | Risultato |
|---|---|
| Senza gli oggetti appesi | **scoperto** (lampada a sospensione diversa) |
| Senza i muri, solai e tetti vicini che si uniscono | **scoperto**: il controllo del passo 3 rifiuta; tolto anche quello, solaio sbagliato |
| Pezzi del fondo non rimessi al loro posto quando un elemento torna fuori da *T* | **scoperto** (la scena degli Snap 3D non è quella del modello) |
| Pezzi nuovi disegnati prima del tratto di fondo che li precede | **scoperto** |
| Giunzioni tra facce uguali non cercate per i pezzi nuovi (White Model) | **scoperto** |
| Giunzioni cercate solo tra i pezzi nuovi, senza i vicini | **scoperto** |
| Scatola del modello senza i pezzi nuovi (ombre, occlusione) | **scoperto** |
| Fondo tenuto dopo la conferma | **scoperto** |
| Risultato tardivo di un'anteprima abbandonata con Esc non scartato | **scoperto** (3 volte su 3) |
| Senza "gli elementi in cui sta" (muro della finestra) | non scoperto |
| Senza gli ingombri dei cavedi | non scoperto |
| Senza chi taglia o è tagliato | non scoperto |
| Senza i vicini aggiunti dopo la ricostruzione | non scoperto |
| Senza "gli elementi in cui sta" e senza il controllo del passo 3 | non scoperto |

Le ultime cinque righe sono regole che, nei casi provati, sono coperte
da un'altra: la ricerca dei vicini prima e dopo lo spostamento trova già
il muro di una finestra, i solai di un cavedio e gli elementi tagliati.
Le ho lasciate perché costano poco e proteggono i casi in cui un
elemento non ha ingombro proprio. Il controllo del passo 3 (provato: è
lui a scoprire la seconda riga) resta la rete di sicurezza.

Non è provabile qui che le mappe della luce (ombre, occlusione) si
rifacciano davvero sulla scheda grafica: serve una GPU. Nel codice si
rifanno a ogni aggiornamento, come con la scena intera.

## 4. Misure

Stesso programma, interruttore B-4 spento (= prima) e acceso. Ambiente:
Linux, solo CPU, profilo `fast`, con i fili di lavoro come nel programma.
Sposta di un muro ("GF South"), 30 fotogrammi a 60 al secondo. Dati
grezzi in [misure-grezze/p7-b4-misure.txt](misure-grezze/p7-b4-misure.txt).

**CPU, filo che disegna la finestra** (mediana a fotogramma; tra
parentesi il massimo):

| Progetto | prima | B-4 |
|---|---|---|
| Casa d'esempio | 0,0 (12,6) ms | 0,0 (14,3) ms |
| BIM 8 | 53,3 (78,7) ms | 9,5 (12,7) ms |
| BIM 16 | 89,0 (144,6) ms | 12,1 (17,8) ms |
| BIM 24 | 131,9 (157,0) ms | 12,9 (24,3) ms |

**Dati mandati alla scheda grafica** a ogni aggiornamento della vista 3D:

| Progetto | prima | B-4 |
|---|---|---|
| Casa d'esempio | 7,65 MB | 7,65 MB (si rifà tutto: *T* oltre metà scena) |
| BIM 8 | 36,4 MB | 6,9 MB |
| BIM 16 | 64,9 MB | 7,0 MB |
| BIM 24 | 93,4 MB | 7,0 MB |

**Ritardo della vista 3D a mouse fermo** (fino a mostrare la posizione
finale): casa 87 → 32 ms; BIM 8 170 → 97 ms; BIM 16 329 → 228 ms; BIM 24
476 → 304 ms.

**CPU e GPU.** Le misure sono tutte di CPU. Qui non c'è una scheda
grafica: il 3D gira su un renderer software, e il tempo che la scheda
impiega a ricevere e disegnare i dati non si può misurare. Si può solo
dire che riceve da 5 a 13 volte meno dati a ogni aggiornamento, e che
disegna lo stesso numero di triangoli di prima (divisi in qualche tratto
in più). La prova sul PC dell'utente è indispensabile.

**Dove va il tempo che resta.** Sul filo di lavoro il ricalcolo costa da
50 a 170 ms in BIM 24 (ricostruzione di *T*, a volte due giri quando lo
spostamento avvicina nuovi elementi, e il controllo del passo 3). Gran
parte è nelle giunzioni dei muri e nelle fondazioni continue, calcolate
sull'intero progetto. Si può ridurre più avanti, ciascuna con misure e
test, senza toccare la rappresentazione.

## 5. Ripristino indipendente

- L'interruttore nel pannello di diagnostica (subito).
- Annullare i commit di B-4: 99bdda8, 0014602 (e e327303, solo documenti). Il commit sul contorno delle stanze (bdc9489) è una
  correzione a sé: annullarlo è innocuo per B-4 tranne che i
  controsoffitti tornerebbero a rifiutare la ricomposizione.

## 6. Collaudo da fare sul PC dell'utente

Indispensabile: qui non c'è una scheda grafica vera (il 3D gira su un
renderer software), né Windows, né i progetti reali.

1. **Fluidità con la vista 3D aperta.** In un progetto grande, con pianta
   e vista 3D affiancate: Sposta di un muro unito ad altri (con porte e
   finestre), maniglia di un muro, Ruota di un muro, Sposta di un
   pilastro. La finestra deve restare fluida; la vista 3D deve seguire
   più da vicino di prima e, a mouse fermo, mostrare subito la posizione
   finale.
2. **Uguale a prima, in 3D.** Durante il movimento e dopo la conferma:
   giunzioni muro–solaio–tetto, strati, porte e finestre con i loro fori,
   materiali e texture, ombre e occlusione (devono spostarsi con
   l'elemento), lampade appese ai controsoffitti.
3. **Tutti gli stili:** Ombreggiato, con spigoli, Linee nascoste, Fil di
   ferro, **White Model** e **Maquette** (niente linee di giunzione tra
   facce uguali che compaiono durante il movimento), raggi X.
4. **Snap 3D** durante Sposta: gli Snap degli altri elementi restano;
   quelli dell'elemento spostato seguono.
5. **Esc, Ctrl+Z, Ctrl+Y, salvataggio:** dopo Esc la vista torna
   esattamente com'era; dopo conferma, Annulla e Ripeti è quella del
   progetto; un progetto salvato si riapre uguale.
6. **OpenGL**, se possibile (o sul PC dove il programma usa OpenGL):
   nessun errore nel registro attività, vista 3D corretta durante il
   movimento.
7. **Progetto piccolo** (casa d'esempio): nessun peggioramento.
8. **Interruttore** "Trasformazione 3D locale (B-4)": spento, tutto come
   prima. Serve a confrontare se qualcosa sembra diverso.

Se qualcosa appare diverso, dire con quale comando, su quale elemento e
in quale stile, se con l'interruttore spento la differenza sparisce, e
allegare il rapporto di diagnostica.

## 7. Limiti residui

Di B-4:
- copie (Ctrl, Specchia, Offset, copie che seguono il cursore): la vista
  3D si rifà intera come prima;
- nei progetti piccoli, dove un elemento tocca più di metà della scena,
  si rifà tutto come prima (è il caso più rapido);
- sezioni e prospetti secondari: come prima (D3 non applicata, punto 1);
- il ricalcolo sul filo di lavoro (50-170 ms in BIM 24) fissa il ritardo
  della vista 3D, non la fluidità della finestra.

Di B-3, ancora validi (vedi [p7-b3-risultati.md](p7-b3-risultati.md)):
- Offset, Specchia e copie con Ctrl di elementi BIM ridisegnano la
  pianta intera; rotazioni ampie; progetti piccoli; primo fotogramma del
  comando lento;
- le tre prove inverse non scoperte (controllo degli elementi nei
  blocchi, intorno aggiunto dove l'elemento arriva, copia del modello
  senza intorno): margini di sicurezza che nei casi provati non servono.

DF-5 (zoom in pianta) resta assegnato a B-5, non toccato.

## 8. Esito del collaudo (6 dicembre)

L'utente ha collaudato l'anteprima `volumen-anteprima-20261206-1810-8929ac4`
sul suo PC, con la sua scheda grafica: **tutte e otto le verifiche
superate**.

Una sola osservazione grafica: in White Model restano alcuni segmenti
delle linee di giunzione tra superfici che sembrano complanari e dello
stesso materiale. Con l'interruttore B-4 spento le linee restano: il
difetto non dipende dalla trasformazione locale 3D (lo confermano anche i
test di B-4, che rendono il 3D di B-4 uguale bit per bit a quello di
prima). Registrato come **CG-1** in
[../difetti-prioritari.md](../difetti-prioritari.md), da verificare anche
in Maquette; non corretto per decisione dell'utente.
