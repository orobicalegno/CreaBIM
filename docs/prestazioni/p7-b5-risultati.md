# P-7 fase B-5: disegno 2D sulla scheda grafica e correzione di DF-5

Autorizzata il 6 dicembre 2026, dopo il collaudo positivo di B-4 ("Autorizzo
esclusivamente B-5"). Piano: [p7-piano.md](p7-piano.md), sezione B-5, con i
requisiti vincolanti dati dall'utente; difetto:
[../difetti-prioritari.md](../difetti-prioritari.md), DF-5.

## 1. Che cosa cambia

**Prima.** La pianta (e ogni vista 2D: sezioni, prospetti, dettagli) era
disegnata a ogni fotogramma dalla CPU: ogni linea, campitura e retino
trasformati in triangoli sullo schermo (in BIM 24 circa 435.000 vertici a
fotogramma) e mandati tutti alla scheda grafica. Per reggere zoom e pan sui
disegni grandi c'erano quattro scorciatoie (DF-5):
1. durante lo zoom si riusavano i triangoli del fotogramma vecchio,
   ingranditi o rimpiccioliti fino a due volte (spessori e definizione che
   cambiano);
2. l'antialiasing (i bordi morbidi delle linee) era spento mentre la
   vista si muoveva;
3. sul disegno riusato mancavano gli elementi scartati prima (fuori dallo
   schermo o troppo piccoli);
4. i retini delle zone tagliate erano sospesi fino a 0,35 s dopo l'ultimo
   scatto della rotella.

**Ora.** Linee, campiture, retini, tratteggi, arredi e simboli della
pianta sono preparati **una volta**, in coordinate del disegno (metri),
e tenuti sulla scheda grafica. A ogni fotogramma la scheda riceve solo
la vista (centro, scala, rotazione: 64 byte) e ricalcola lei dove cade
ogni punto. Così zoom e pan:
- non rifanno nulla sulla CPU e non mandano dati alla scheda;
- non hanno più bisogno di scorciatoie: le quattro sono **tolte** (non
  attenuate) quando il nuovo disegno è attivo. Ogni fotogramma in
  movimento è identico a quello a vista ferma nella stessa posizione.

**La qualità è quella di prima, non una nuova.** Il programma della scheda
(shader) rifà esattamente i calcoli di egui, la libreria che disegnava la
pianta:
- spessori in pixel, bordi morbidi larghi un pixel, estremità delle
  linee;
- linee orizzontali e verticali allineate ai pixel come prima (anche con
  le scale di Windows 125%, 150%, 200%);
- retini che compaiono e scompaiono alle stesse scale di prima (quando
  le loro linee sono a più di 3 pixel l'una dall'altra);
- carta scura, elementi sbiaditi, raggi X, selezione ed evidenziazioni
  con gli stessi colori;
- l'ordine di disegno (che cosa copre che cosa) rispettato: testi, quote,
  etichette, cartellini, immagini e linee guida restano disegnati da egui
  come prima, intercalati nel punto giusto.

**Precisione.** I punti sono tenuti sulla scheda in doppia parte (parte
grossa + resto) e la differenza dal centro della vista è calcolata prima
di passare in pixel: anche un disegno georeferenziato a 5.000 km
dall'origine è posto al centesimo di pixel (provato). Gli elementi lunghi
più di 10 km (rari: linee di costruzione su un'area) restano disegnati
da egui, dove questa precisione non sarebbe garantita.

**Modifiche a pochi elementi e selezioni grandi.** Mentre un comando o una
maniglia sposta qualcosa, la pianta di ogni fotogramma (già rifatta solo
dove cambia da B-2 e B-3) viene confrontata elemento per elemento con
quella tenuta sulla scheda:
- gli elementi uguali si disegnano da quella;
- solo quelli cambiati si preparano e si mandano per quel fotogramma;
- quando il disegno si ferma (due fotogrammi uguali), o se cambia più di
  un quarto della pianta, si rifà quello tenuto una volta.

Una selezione (anche di tutto) rifà il disegno tenuto una volta, non a
ogni fotogramma.

**Architettura comune.** È lo stesso percorso per CAD e BIM, per piante,
sezioni, prospetti e dettagli, e per i fogli: tutto passa da un'unica
funzione di disegno degli elementi (`ink_item`) che scrive o sullo
schermo come prima o nel disegno tenuto sulla scheda. Il 3D non è
toccato.

**Protezioni.** Se la scheda grafica rifiuta il programma all'avvio, la
pianta torna da sola al disegno di prima e il motivo va nel registro
attività. Nessun blocco.

### Interruttore

Nel pannello di diagnostica: **"Pianta su scheda grafica (B-5)"**, acceso
per impostazione. Spento, la pianta si disegna esattamente come prima di
B-5 (scorciatoie di DF-5 comprese, per poter confrontare). Il suo stato è
scritto nei rapporti di diagnostica, con l'indicazione se la scheda è
disponibile.

## 2. Che cosa le prove hanno trovato strada facendo

- **Linee orizzontali e verticali.** egui le sposta al pixel con regole
  precise (centro del pixel o bordo secondo lo spessore, estremità
  accorciate di un quarto di pixel). Rifatte identiche nello shader,
  compresi i casi limite: segmenti di lunghezza zero (un trattino di un
  pixel), segmenti così corti che le estremità si sovrappongono.
- **Tratteggi.** egui divide la linea in trattini e ne arrotonda ciascuno
  ai pixel; la scheda li calcola lungo la linea. A parità di posizione un
  trattino può risultare mezzo pixel più lungo o più corto, ma su più
  posizioni l'inchiostro è lo stesso entro il 5% (provato) e i trattini
  stanno negli stessi punti.
- **Coincidenze di arrotondamento.** Una linea inclinata che, con una
  certa rotazione della vista, risulta esattamente orizzontale sullo
  schermo viene allineata ai pixel da egui e non dalla scheda: differenza
  di un quinto di pixel, solo per quella rotazione. Lasciata, documentata
  nel test.

## 3. Test

**Equivalenza con egui** (`crates/creabim-app/src/plangpu_tests.rs`):
- tutti i tipi di tratto (orizzontali, verticali, inclinati, polilinee con
  angoli dolci e acuti, chiuse, spessori di ogni penna, segmenti di
  lunghezza zero), a 4 scale di Windows × 4 zoom × 4 rotazioni, vicino
  all'origine e a 5.000 km: **gli stessi triangoli di egui, vertice per
  vertice, entro un centesimo di pixel**;
- colori sbiaditi e carta scura: identici;
- retini: compaiono alle stesse scale;
- tratteggi: stesso inchiostro (entro un quinto per posizione, un
  ventesimo su quattro posizioni) e pixel diversi solo alle estremità
  dei trattini;
- **le piante intere** della casa d'esempio e della casa multistrato, in
  pianta normale, con tutto selezionato e a raggi X: gli stessi triangoli
  di egui.

**Lo shader su una scheda grafica** (software, lavapipe): la casa
multistrato e linee tratteggiate a 5.000 km dall'origine, ruotate, a
scale diverse, disegnate dal vero programma della scheda e rilette pixel
per pixel: stesso inchiostro di egui entro il 5%, quasi nessun pixel
diverso. Prova che lo shader è valido per wgpu e fa quello che fa la
copia di riferimento sulla CPU. Nella CI su Windows probabilmente gira
sulla scheda software di Windows (WARP, DirectX 12); dove non c'è nessuna
scheda la prova lo dice e passa.

**Il programma intero** (`crates/creabim-app/src/p7b5_tests.rs`, con il
nuovo disegno acceso):
- **DF-5:** zoom lento, zoom rapido avanti e indietro, pan lento e
  rapido, su 1000 linee CAD, sulla casa BIM e sulla casa multistrato:
  l'ultimo fotogramma in movimento è **identico** a quello a vista ferma
  nella stessa posizione (tutti i triangoli della scheda, tutti i testi,
  quote e simboli); il disegno tenuto non viene rifatto durante il
  movimento; nessun dato mandato oltre alla vista;
- **zoom ancorato al cursore:** il punto sotto il cursore resta sotto il
  cursore entro un centesimo di pixel, a ogni scatto;
- **Sposta** di 1 linea su 3, 160 su 200, 1000 su 1000 e di un muro della
  casa, a più fotogrammi e dopo la conferma: quello che la scheda
  disegna è identico a un disegno rifatto da capo; con pochi elementi si
  manda solo ciò che è cambiato;
- **selezioni** di una linea, di tutto, di niente: identiche a un disegno
  rifatto da capo.

Restano verdi tutti i test precedenti (B-0, B-1, B-S, B-2, B-3, B-4, Snap
2D e 3D, menu web, l'intera suite), oltre a `cargo fmt --check` e
`cargo clippy`. Nei test il disegno nuovo è acceso solo dove serve (non
c'è una scheda grafica): gli altri test girano col percorso di prima, che
resta disponibile con l'interruttore.

### Prove inverse

Ho introdotto di proposito un errore alla volta e rilanciato i test.

| Errore introdotto | Risultato |
|---|---|
| Il vecchio percorso (le quattro scorciatoie di DF-5) al posto del nuovo | **scoperto**: in movimento 481 pezzi disegnati, a vista ferma 5214 |
| Disegno rifatto a ogni scatto di zoom | **scoperto** (disegno tenuto rifatto) |
| Elementi cambiati riconosciuti solo dall'identificativo | **scoperto** (lo spostamento non arriva alla scheda) |
| Shader senza la doppia precisione | **scoperto** (1149 pixel diversi a 5.000 km) |
| Shader senza l'allineamento ai pixel | **scoperto** (185 pixel diversi) |

## 4. Misure

Tre versioni dello stesso banco, a turni alternati nella stessa sessione
(la macchina ha un rumore di circa ±30% tra un giro e l'altro, per
questo i turni):
- **prima**: la versione 79362dd (fine di B-4), compilata a parte;
- **B-5 spento**: questa versione con l'interruttore spento (il percorso
  di prima, per confronto e come riserva);
- **B-5 acceso**: questa versione come viene consegnata.

Ambiente: Linux, **solo CPU**, profilo `fast`, finestra 1600 × 1000. Il
tempo misurato è quello del filo che prepara il fotogramma (interfaccia e
preparazione dei triangoli di egui). Il lavoro della scheda grafica non
si può misurare qui (vedi sotto). Dati grezzi in
[misure-grezze/p7-b5-misure.txt](misure-grezze/p7-b5-misure.txt).

### Zoom e pan

Millisecondi a fotogramma: mediana / p95 / massimo, su tre giri.

| Scenario | prima | B-5 spento | B-5 acceso |
|---|---|---|---|
| CAD 10000 linee: zoom lento | 1,74 / 4,57 / 15,9 | 2,67 / 3,63 / 13,3 | 1,65 / 2,21 / 10,0 |
| CAD 10000 linee: zoom rapido | 2,35 / 6,37 / 9,5 | 3,33 / 8,31 / 13,7 | 2,00 / 3,00 / 18,7 |
| CAD 10000 linee: pan lento | 1,66 / 1,84 / 2,2 | 2,04 / 2,89 / 4,5 | 1,23 / 1,47 / 2,1 |
| CAD 10000 linee: pan rapido | 1,86 / 1,99 / 22,8 | 2,02 / 2,95 / 3,8 | 1,34 / 1,54 / 2,9 |
| CAD 10000 linee: fine del movimento | 3,85 / 4,93 / 9,1 | 5,58 / 7,02 / 15,9 | 2,31 / 3,12 / 7,0 |
| CAD 10000 linee: mouse che si muove, vista ferma | 3,21 / 4,46 / 8,0 | 4,56 / 5,81 / 8,2 | 4,07 / 5,83 / 17,3 |
| BIM 8: zoom lento | 2,02 / 3,99 / 15,8 | 2,61 / 6,06 / 18,4 | 1,07 / 1,59 / 3,1 |
| BIM 8: zoom rapido | 3,37 / 9,93 / 20,1 | 4,12 / 11,70 / 21,7 | 1,31 / 1,65 / 3,5 |
| BIM 8: pan lento | 1,65 / 1,72 / 7,7 | 2,32 / 2,59 / 4,4 | 1,04 / 1,61 / 2,5 |
| BIM 8: pan rapido | 2,14 / 2,37 / 4,0 | 2,49 / 2,86 / 3,2 | 1,00 / 1,31 / 3,1 |
| BIM 8: fine del movimento | 10,73 / 14,13 / 26,6 | 14,37 / 19,15 / 20,3 | 8,49 / 9,05 / 15,8 |
| BIM 8: mouse che si muove, vista ferma | 8,28 / 8,91 / 12,2 | 10,01 / 12,51 / 19,8 | 9,05 / 11,34 / 20,4 |
| BIM 24: zoom lento | 6,25 / 15,88 / 45,8 | 4,81 / 10,46 / 61,9 | **2,23 / 3,49 / 5,6** |
| BIM 24: zoom rapido | 12,37 / 38,24 / 61,6 | 13,22 / 41,70 / 68,0 | **3,01 / 3,44 / 5,7** |
| BIM 24: pan lento | 5,33 / 6,23 / 10,2 | 6,01 / 7,81 / 24,5 | **2,02 / 2,32 / 5,4** |
| BIM 24: pan rapido | 4,77 / 5,88 / 11,2 | 4,49 / 4,80 / 6,1 | **2,04 / 2,18 / 3,5** |
| BIM 24: fine del movimento | 44,06 / 49,76 / 68,5 | 45,87 / 54,07 / 56,7 | **22,26 / 27,49 / 31,1** |
| BIM 24: mouse che si muove, vista ferma | 28,61 / 36,58 / 46,8 | 29,75 / 37,95 / 62,4 | 23,62 / 28,14 / 43,9 |

Che cosa dicono:
- **Zoom e pan costano poco e soprattutto in modo regolare**: in BIM 24 lo
  zoom rapido passa da 12 ms di mediana e 38-62 ms di punte a 3 ms e
  meno di 6 ms di punta. Prima il costo dipendeva da quando la pianta
  veniva ridisegnata da capo (ogni volta che il disegno riusato era
  ingrandito o rimpicciolito di due volte): da qui le punte.
- **Il primo fotogramma a movimento finito** (quando prima tornavano
  retini e bordi morbidi) si dimezza in BIM 24 (44 → 22 ms): non c'è più
  niente da rifare.
- **Triangoli preparati dalla CPU a ogni fotogramma**: in BIM 24 da
  435.000 vertici a circa 16.000 (testi, quote, simboli restano a egui);
  il loro tempo di preparazione da 2,8-3,4 ms a 0,3 ms.
- **Mouse che si muove a vista ferma**: uguale entro il rumore (in CAD
  10000 e BIM 8 un po' sopra, in BIM 24 sotto). Lì il tempo va quasi
  tutto nella ricerca dell'elemento sotto il cursore e negli Snap, che
  B-5 non tocca (nota sotto).
- **B-5 spento** è il percorso di prima: le differenze con "prima" stanno
  dentro il rumore della macchina (per lo stesso programma "prima" ho
  misurato 3,6 e 4,7 ms nello stesso caso in due giri). Ho cercato una
  causa nel caso più sospetto (Sposta 1000 linee, 59-81 ms contro 46-51
  in tre giri): togliendo un riferimento al disegno che restava in vita
  un fotogramma in più, in due giri ulteriori "prima" ha dato 50 e 62 ms
  e "spento" 43 e 71. Non risulta una regressione, ma non posso
  escludere qualche punto percentuale.

### Spostare elementi (comandi)

Un giro (sono banchi lunghi), fotogramma mediana / p95 e conferma, ms.

| Caso | prima | B-5 spento | B-5 acceso |
|---|---|---|---|
| Sposta 1 linea su 10000 | 44,9 / 54,0, 106 | 45,2 / 57,1, 102 | 36,2 / 39,0, 89 |
| Sposta 160 linee su 10000 | 51,2 / 77,2, 115 | 66,8 / 80,1, 167 | 52,9 / 72,8, 123 |
| Sposta 640 linee su 10000 | 60,9 / 64,4, 151 | 71,7 / 97,8, 158 | 45,7 / 49,4, 115 |
| Sposta 1000 linee su 10000 (3 giri) | 45-51 | 59-81 | 47-53 |
| Sposta 10000 linee su 10000 | 185 / 201, 222 | 208 / 236, 272 | 171 / 244, 320 |
| Sposta 1 linea su 10000, con vista 3D accanto | 55,5 / 98,4, 120 | 57,1 / 70,8, 108 | 47,0 / 60,3, 112 |
| Sposta 1 muro (casa) | 19,8 / 25,7, 55 | 23,4 / 26,1, 70 | 18,6 / 23,0, 50 |
| Sposta gruppo misto (casa) | 26,9 / 30,7, 58 | 22,4 / 27,9, 66 | 20,9 / 28,3, 50 |
| BIM 24: Sposta 1 muro | 290 | 254 | 212 |
| BIM 24: Sposta 1 pilastro | 257 | 218 | 153 |
| BIM 24: Sposta i muri di una copia | 281 | 254 | 255 |

Durante i comandi il costo resta dominato dal ricalcolo della pianta
(B-2, B-3), che B-5 non cambia: B-5 toglie la preparazione dei triangoli
di tutto ciò che non cambia, e manda alla scheda solo gli elementi
cambiati. Il guadagno è quindi moderato (da nulla a circa un terzo, in un solo giro), le
ottimizzazioni precedenti restano attive (le colonne "B-2" e "B-3" dei
banchi), e nessun caso peggiora oltre il rumore.

### Dati mandati alla scheda grafica

Calcolati da ciò che la pianta chiede di disegnare (non misurati su una
scheda):
- **zoom e pan: 0,75-2,7 kB a fotogramma** (le viste, una per ogni tratto
  di disegno tra due testi); prima ogni fotogramma mandava tutti i
  triangoli della pianta (in BIM 24, 435.000 vertici: circa 8 MB);
- il disegno tenuto sulla scheda si manda una volta: da 0,4 MB (casa
  multistrato) a 42 MB (BIM 24), e di nuovo solo quando cambia
  (conferma, Annulla, selezione, stile);
- durante un comando, a ogni fotogramma solo gli elementi cambiati.

### CPU e GPU

Le misure sono **tutte di CPU**. Qui la scheda grafica è software e il
suo tempo non è rappresentativo; su una scheda vera il lavoro in più è
far passare per lo shader tutti i vertici del disegno tenuto a ogni
fotogramma (in BIM 24 circa 900.000), un carico normale per qualunque
scheda recente ma da **verificare sul PC dell'utente**, anche sulle
schede integrate. La memoria della scheda usata per la pianta è quella
del disegno tenuto (fino a 42 MB in BIM 24).

### Nota: costi che non sono di grafica

A vista ferma col mouse che si muove (e nel primo fotogramma dopo il
movimento) il tempo che resta, in BIM 24 23-28 ms, è quasi tutto della
ricerca dell'elemento sotto il cursore (circa 13 ms) e degli Snap (circa
6 ms). Non è grafica e non fa parte di B-5: lo segnalo senza correggerlo,
per non allargare la fase.

## 5. Ripristino indipendente

- L'interruttore nel pannello di diagnostica (subito).
- Annullare il commit di B-5 sul codice (`34b90d0`, "P-7 B-5: pianta disegnata dalla scheda grafica, DF-5 corretto"); questo resoconto è in un commit a parte, di sola documentazione.

## 6. Collaudo da fare sul PC dell'utente

Indispensabile: qui non c'è una scheda grafica vera (solo quella
software), né Windows con le sue scale, né i progetti reali. Con
l'anteprima di B-5 e il pannello di diagnostica a portata di mano:

1. **Zoom con la rotella, lento e veloce**, su una pianta BIM con muri
   tagliati e retini, arredi, testi e quote: durante lo zoom non deve
   cambiare nulla di spessore, morbidezza dei bordi o definizione; i
   retini, gli arredi, i testi e le quote non devono mai sparire, né per
   un fotogramma. Lo zoom deve restare ancorato al cursore.
2. **Pan** con il tasto centrale, lento e veloce: come sopra.
3. **Lo stesso su un DXF grande** (il più grande che usate): la velocità
   di zoom e pan deve essere almeno quella di oggi.
4. **Confronto con l'interruttore** "Pianta su scheda grafica (B-5)"
   (pannello di diagnostica): spento, si deve rivedere il difetto DF-5
   (è il percorso di prima); acceso, a vista ferma il disegno deve
   essere **uguale** a quello con l'interruttore spento: spessori delle
   penne, tratteggi delle linee nascoste, retini, colori, selezione.
5. **Scale di Windows** 100%, 125%, 150% (e 200% se possibile), con lo
   stesso controllo del punto 4: linee orizzontali e verticali nitide,
   non sfocate su due pixel.
6. **Sposta, Ruota, maniglie** su un muro, su una linea e su una
   selezione grande (molte linee o un piano intero): il disegno deve
   seguire come prima, senza scatti in più; dopo la conferma, uguale.
7. **Selezione** di un elemento e di tutto (Ctrl+A), raggi X, elementi
   sbiaditi o nascosti dalle sostituzioni grafiche: come prima.
8. **Carta scura** (se la usate), **fogli** con più finestre, **sezioni e
   prospetti**: come prima.
9. **Pianta e 3D affiancati**: zoom e pan nella pianta e orbita nel 3D,
   nessun peggioramento; menu, sottomenu, menu contestuali, pannelli e
   Snap come prima.
10. **Registro attività** (dopo l'avvio): non deve esserci la riga "plan
    on the graphics card off"; se c'è, copiarla nel rapporto.
11. **OpenGL**, se possibile (o sul PC dove il programma usa OpenGL): la
    pianta deve comparire uguale.

Se qualcosa appare diverso: dire dove (vista, zoom, scala di Windows), se
con l'interruttore spento sparisce, e allegare il rapporto di
diagnostica (che riporta lo stato dell'interruttore).

## 7. Limiti residui e cose non verificate qui

- **Non verificato su una scheda grafica vera**, né su Windows con le
  sue scale, né con OpenGL: solo sulla scheda software di Linux
  (lavapipe, Vulkan) e, se la CI di Windows la trova, su quella software
  di Windows (WARP, DirectX 12). La validazione dello shader non
  equivale a una prova su una scheda vera.
- **Sezioni, prospetti, dettagli e fogli** usano lo stesso percorso della
  pianta, ma le prove automatiche di movimento e di spostamento sono
  state fatte sulle piante; le altre viste sono da guardare nel
  collaudo (punto 8).
- **Tratteggi**: un singolo trattino può risultare mezzo pixel più lungo
  o più corto che con egui, secondo dove cade (stesso inchiostro in
  media). **Linee inclinate esattamente orizzontali sullo schermo per
  una rotazione della vista**: un quinto di pixel di differenza.
- **Elementi più lunghi di 10 km** restano disegnati da egui.
- **Durante i comandi** il costo resta quello del ricalcolo della pianta
  (B-2, B-3); a mouse fermo quello della ricerca sotto il cursore e degli
  Snap (non grafica, non toccato).
- **Memoria**: il disegno della pianta tenuto sulla scheda (fino a 42 MB
  in BIM 24) e una copia del disegno tenuta dal programma per
  riconoscere quando non cambia.
- **CG-1** (giunzioni in White Model) non è toccato: riguarda il 3D.

## 8. Esito del collaudo (7 dicembre)

L'utente ha collaudato l'anteprima `volumen-anteprima-20261206-2353-e0530db`
sul suo PC, con la sua scheda grafica: **tutte e dieci le verifiche
superate**. Lo zoom di DF-5 risulta risolto nella configurazione grafica
usata. L'elenco della sezione 6 aveva una prova in più, facoltativa
(OpenGL, punto 11): resta da fare nel collaudo finale del motore, con le
altre configurazioni grafiche.

Resta aperto **CG-1** (segmenti residui delle linee di giunzione tra
superfici complanari dello stesso materiale), indipendente da B-5.
