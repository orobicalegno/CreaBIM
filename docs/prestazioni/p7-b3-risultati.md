# P-7 fase B-3: ricostruzione locale BIM in pianta

Autorizzata dall'utente il 6 dicembre 2026 e fatta lo stesso giorno.
Piano: [p7-piano.md](p7-piano.md), fase B-3. Anteprima con il codice:
`volumen-anteprima-20261206-1308-4dbae62`. Questo rapporto è stato
aggiunto in un commit successivo, che contiene solo documenti.

## 1. Che cosa cambia

Con B-2, durante Sposta, Ruota, Scala, Specchia, Offset, le maniglie e le
copie con Ctrl, la pianta veniva ridisegnata solo dove cambiava, ma solo
per linee, forme, schizzi e note. Muri, porte, finestre, pilastri, solai,
stanze, quote ed etichette facevano ancora ridisegnare tutta la pianta a
ogni movimento: più di 3 secondi a fotogramma nel progetto più grande del
banco.

Con B-3 anche questi elementi vengono ridisegnati solo insieme a ciò che
dipende da loro. Il programma ricava l'insieme *T* degli elementi da
rifare:
- ciò che il comando cambia, compresi i muri uniti che si allungano;
- ciò che ne dipende: porte e finestre del muro, quote associate,
  etichette;
- gli elementi la cui marca cambia numero;
- i vicini (muri uniti, stanze, solai);
- i vicini dei vicini (vedi il punto 2).

Questi elementi vengono ridisegnati:
- con le stesse funzioni della pianta intera;
- su una copia del modello che contiene anche ciò che sta entro 1 m da
  loro;
- con le marche del progetto intero.

I tratti nuovi tornano al loro posto nel disegno del progetto com'era (il
"fondo"): uno per uno se il loro numero non cambia, a blocchi se cambia
(un muro che si accorcia ha meno tratti). Poi le etichette vengono
ricollocate e lo stile grafico applicato su tutta la pianta, come prima.

**Controlli di sicurezza.** Se uno di questi fallisce, si ridisegna la
pianta intera, come prima:
- disegnati com'erano prima del comando, gli elementi di *T* devono dare
  esattamente i tratti del fondo, a dimostrare che la copia ridotta del
  modello contiene tutto ciò che serve;
- i blocchi di tratti devono restare gli stessi, nello stesso ordine;
- se *T* è più di metà della pianta, conviene disegnarla tutta. Il
  programma lo ricorda per il resto del comando, così nella casa piccola
  non si perde tempo.

**Cosa resta come prima (pianta intera):**
- Offset e Specchia dei muri e le copie con Ctrl di elementi BIM. Creano
  un elemento nuovo, e non si può sapere dove vadano i suoi tratti tra
  quelli del fondo.
- Le rotazioni che portano un muro lontano, facendo sparire o cambiare
  forma alle stanze che chiudeva.
- I progetti piccoli, dove *T* è quasi tutta la pianta.

**Interruttore** nel pannello di diagnostica: "Ricostruzione locale BIM
(B-3)", acceso di serie. Spento, il programma si comporta com'era dopo
B-2, senza bisogno di ricompilare. Il rapporto di diagnostica ne riporta
lo stato.

## 2. Che cosa i test hanno trovato strada facendo

- **Marche.** Porte e finestre sono numerate su tutto il progetto. Un
  disegno parziale le numererebbe in modo diverso, perciò il disegno
  parziale ora riceve le marche del progetto intero (commit 582c96f).
- **Vicini dei vicini.** Spostando una finestra nel muro ovest della casa
  cambiavano all'ultima cifra decimale le linee tra gli strati del muro
  sud, nell'angolo dove i due muri si uniscono. L'insieme *T* definito in
  B-0 non lo prevedeva. Ora comprende anche i vicini degli elementi
  vicini (commit 76274ad). Il test di B-0 che verifica *T* continua a
  passare.
- **Stanze.** Il contorno di una stanza può partire da un vertice
  qualsiasi anche nel disegno intero: lo stesso poligono cambia solo il
  punto di partenza da un disegno all'altro (comportamento già noto da
  B-2). Il confronto lo considera uguale, come già facevano i test di
  equivalenza.

## 3. Test

Tutti confrontano il disegno mostrato con la pianta intera del modello
mostrato, rifatta da zero, tratto per tratto e nello stesso ordine.

- **geom, `every_bim_element_moved_draws_the_whole_plan`:** ogni muro,
  apertura, stanza, pilastro, trave, solaio, scala, ringhiera, oggetto e
  quota della casa e della casa multistrato, spostato in due direzioni,
  in tutte le piante.
- **geom, `a_wall_moved_draws_the_whole_plan`:** sostituisce
  `a_wall_moved_is_drawn_whole`. È un **cambiamento voluto**: prima il
  test verificava solo che la pianta fosse intera, ora verifica che sia
  identica; con B-3 spento resta intera.
- **app, `p7b3_tests.rs`** (progetto con tre case):
  - un muro unito (della casa e dell'ultima copia) con Sposta, Ruota,
    Scala, Specchia e Offset;
  - porta, finestra, pilastro, solaio e quota;
  - tutti i muri di una copia e il suo gruppo misto, cioè molti elementi
    insieme;
  - la maniglia di un muro;
  - le copie con Ctrl;
  - l'interruttore spento;
  - marche rinumerate.

  Ogni caso viene provato con conferma, Annulla, Ripeti ed Esc.
- Restano verdi tutti i test di B-0, B-1, B-S (Snap) e B-2 e l'intera
  suite (`cargo test --workspace`), oltre a `cargo fmt --check`,
  `cargo clippy` e i test dei menu web.

### Prove inverse

Ho introdotto di proposito un errore alla volta e rilanciato i test.

| Errore introdotto | Risultato |
|---|---|
| Senza i vicini dei vicini | **scoperto**: un test di geom e uno dell'app falliscono |
| Senza il controllo sul fondo | **scoperto**: due test di geom falliscono |
| Marche di prima del comando usate dopo lo spostamento | **scoperto** dal test `elements_numbered_again_draw_their_new_marks` (aggiunto apposta: alla prima prova nessun test lo scopriva) |
| Senza il controllo degli elementi nei blocchi | non scoperto |
| Senza l'intorno aggiunto dove l'elemento arriva | non scoperto |
| Copia del modello senza intorno | non scoperto |

Le ultime tre righe sono margini di sicurezza che nei casi provati non
servono. *T*, con i vicini dei vicini, contiene già quello che serve per
disegnare i tratti di *T*, e nessun caso provato cambia l'ordine dei
blocchi. Li ho lasciati perché il controllo sul fondo, che è stato
provato, protegge solo la posizione di partenza.

## 4. Misure (prima = B-2, dopo = B-3)

Le misure sono state prese sullo stesso programma, alternando prima e dopo
caso per caso, in due giri. Ambiente: Linux, solo CPU, profilo `fast`, 10
fotogrammi per caso. I tempi riportati sono la mediana del tempo a
fotogramma mentre l'elemento segue il cursore, in ms, nei due giri. Dati
completi in
[misure-grezze/p7-b3-turni.txt](misure-grezze/p7-b3-turni.txt).

| Caso | elementi | prima | B-3 |
|---|---|---|---|
| Casa: Sposta 1 muro | 640 | 16,9 / 20,1 | 18,7 / 19,4 |
| Casa: Offset 1 muro | 646 | 22,8 / 24,0 | 22,5 / 30,4 |
| Casa multistrato: Sposta 1 muro | 109 | 5,1 / 4,5 | 4,0 / 4,2 |
| BIM 8: Sposta 1 muro | 1.680 | 431 / 426 | 108 / 98 |
| BIM 8: Sposta 1 muro della casa (stanze, quote) | 1.680 | 440 / 435 | 83 / 96 |
| BIM 8: Sposta 1 pilastro | 1.680 | 417 / 437 | 75 / 73 |
| BIM 8: Sposta i muri di una copia | 1.680 | 417 / 426 | 89 / 97 |
| BIM 8: Sposta gruppo misto di una copia | 1.680 | 421 / 470 | 100 / 96 |
| BIM 8: Maniglia 1 muro | 1.680 | 456 / 429 | 84 / 82 |
| BIM 8: Ruota 1 muro | 1.680 | 469 / 454 | 491 / 350 |
| BIM 16: Sposta 1 muro | 2.720 | 1.401 / 1.458 | 141 / 146 |
| BIM 16: Sposta 1 muro della casa | 2.720 | 1.548 / 1.463 | 210 / 175 |
| BIM 16: Sposta i muri di una copia | 2.720 | 1.411 / 1.420 | 212 / 180 |
| BIM 16: Maniglia 1 muro | 2.720 | 1.456 / 1.389 | 160 / 156 |
| BIM 16: Ruota 1 muro | 2.720 | 1.395 / 1.443 | 238 / 217 |
| BIM 24: Sposta 1 muro | 3.760 | 3.061 / 3.105 | 244 / 215 |
| BIM 24: Sposta 1 muro della casa | 3.760 | 3.151 / 3.032 | 278 / 252 |
| BIM 24: Sposta 1 pilastro | 3.760 | 2.668 / 2.897 | 230 / 177 |
| BIM 24: Sposta i muri di una copia | 3.760 | 3.150 / 2.841 | 279 / 297 |
| BIM 24: Sposta gruppo misto di una copia | 3.760 | 2.950 / 2.949 | 287 / 291 |
| BIM 24: Maniglia 1 muro | 3.760 | 2.937 / 2.902 | 260 / 229 |
| BIM 24: Ruota 1 muro | 3.760 | 3.267 / 2.933 | 477 / 475 |
| BIM 24: Offset 1 muro (copia: pianta intera) | 3.760 | 2.867 / 2.777 | 2.927 / 2.994 |

**Come leggere i numeri:**
- **Primo fotogramma del comando.** Resta lento, perché prepara il fondo
  e i controlli: in BIM 24 circa 3 s contro 6 s prima, in BIM 8 circa
  0,5 s contro 0,8 s. Per questo il p95 delle misure grezze è alto anche
  con B-3. I fotogrammi successivi sono quelli della tabella.
- **Porta.** Scorre lungo il muro e cambia poco a ogni movimento: la
  mediana è bassa in entrambi i casi. Con B-3 il primo fotogramma si
  dimezza.
- **Casa piccola e Offset.** Le differenze rientrano nella variabilità
  tra i giri (per esempio Casa: Offset dà 22,5 contro 22,8 nel primo giro
  e 30,4 contro 24,0 nel secondo). In questi casi B-3 disegna la pianta
  intera come prima.
- **Dove va il tempo che resta.** In BIM 24 resta circa un quarto di
  secondo a fotogramma. Di questi, circa 25 ms in BIM 8 sono la
  ricomposizione e il passaggio finale (etichette, stile) su tutta la
  pianta; il resto è il disegno a schermo di tutta la pianta, che B-3 non
  tocca (riguarda B-5).
- **Indice spaziale (A3).** Il piano lo indicava come necessario, ma non
  è servito: la ricerca dei vicini scorre il fondo una volta a
  fotogramma e costa pochi ms.

## 5. Ripristino indipendente

Per tornare al comportamento di prima ci sono due strade:
- l'interruttore nel pannello di diagnostica (subito);
- annullare i tre commit di B-3: 582c96f, 76274ad, 4dbae62. Il secondo
  corregge anche il *T* di B-0; annullarlo è innocuo, ma riporta il
  difetto trovato al punto 2.

## 6. Collaudo da fare sul PC dell'utente

Indispensabile: nessuna di queste cose si può provare qui (GPU vera,
Windows, progetti reali).

1. **Fluidità in un progetto grande.** In un progetto con molti muri
   (diverse centinaia):
   - Sposta di un muro unito ad altri, con porte e finestre;
   - trascinamento della maniglia di un muro;
   - Sposta di un pilastro;
   - Sposta di un gruppo di muri.

   Il disegno deve seguire il cursore molto più fluido di prima. Il primo
   istante dopo l'avvio del comando può restare più lento.
2. **Uguale a prima.** Durante i movimenti devono apparire esattamente
   come dopo la conferma:
   - giunzioni dei muri;
   - strati e campiture dei muri multistrato;
   - porte e finestre;
   - stanze, con nome e superficie;
   - quote associate;
   - marche ed etichette di porte e finestre.
3. **Conferma, Esc, Ctrl+Z, Ctrl+Y, salvataggio.** Dopo questi comandi
   tutto deve funzionare come prima, e dopo la conferma il disegno deve
   essere quello che si vedeva.
4. **Snap.** Durante Sposta di un muro, con OSNAP acceso, anche con la
   vista 3D accanto: gli Snap degli altri muri restano dove sono; quelli
   del muro spostato seguono (come in B-S).
5. **Progetto piccolo** (la casa d'esempio): nessun peggioramento.
6. **Interruttore** "Ricostruzione locale BIM (B-3)" nel pannello di
   diagnostica: spento, tutto come prima di B-3. Serve a confrontare se
   qualcosa sembra diverso.

Se qualcosa appare diverso, dire con quale comando e su quale elemento,
se con l'interruttore spento la differenza sparisce, e allegare il
rapporto di diagnostica.

## 7. Esito del collaudo (6 dicembre)

L'utente ha collaudato l'anteprima `volumen-anteprima-20261206-1308-4dbae62`
sul suo PC: **tutte e sette le verifiche superate**. Nessuna differenza
segnalata tra anteprima e risultato confermato.

Durante il collaudo ha documentato di nuovo, con un video, il difetto
DF-5 dello zoom (non legato a B-3, che non tocca la navigazione): vedi
[../difetti-prioritari.md](../difetti-prioritari.md). Resta assegnato a
B-5.

Restano validi e documentati qui sopra:
- i limiti di B-3 (punto 1: Offset, Specchia e copie con Ctrl di
  elementi BIM ridisegnano la pianta intera; rotazioni ampie; progetti
  piccoli; primo fotogramma del comando lento);
- le tre prove inverse non scoperte (punto 3), cioè i margini di
  sicurezza che nei casi provati non servono.
