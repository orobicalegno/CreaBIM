# P-7 fase B-2: la pianta rifatta solo dove cambia (5 dicembre 2026)

Autorizzazione dell'utente (5/12): "Autorizzo la fase B-2 – Trasformazione
dinamica 2D. Procedi secondo il piano già concordato", con l'obiettivo di
"eliminare la ricostruzione completa del disegno durante le
trasformazioni, riutilizzando la geometria grafica già disponibile e
aggiornando soltanto ciò che è necessario", e la verifica di OS-2.

Tutto ciò che segue è verificato **nel banco senza interfaccia** (pianta
disegnata da egui senza finestra, eventi del mouse simulati) e con i test
della geometria. **Non verificato:** il PC dell'utente (WebView2, GPU
vera, scala di Windows), la vista 3D vera.

## 1. Che cosa cambia

**Prima:** durante un comando (Sposta, Ruota, Scala, Specchia, Offset,
copie con Ctrl) o il trascinamento di una maniglia, a ogni fotogramma la
pianta veniva **ridisegnata tutta** dal modello di anteprima: con 10.000
linee, circa 100 ms a fotogramma anche per spostarne una.

**Ora (B-2):**
1. All'inizio del comando la pianta del progetto **com'era** viene
   disegnata una volta (il *fondo*), prima delle passate finali (testi
   spostati per non sovrapporsi, quote interrotte, stile grafico).
2. A ogni fotogramma si trovano gli elementi che l'anteprima ha cambiato
   e si disegnano **soltanto loro**, con le stesse funzioni della pianta
   intera, su una copia del modello che contiene loro e ciò che non si
   disegna (livelli, materiali, tipi, stili, strati...).
3. I loro tratti prendono il posto di quelli vecchi nel fondo, **nello
   stesso ordine**; le copie (Specchia, Ctrl) vanno in fondo, dove la
   pianta intera le metterebbe.
4. Le passate finali si rifanno sul disegno intero, come prima.

Il risultato è **lo stesso disegno della pianta intera, tratto per
tratto, nello stesso ordine**: nessuna approssimazione, nessuna tolleranza.

**Rispetto al piano** (che parlava di "trasformare le primitive", M1):
invece di spostare i tratti già disegnati, si ridisegnano gli elementi
cambiati. È più sicuro: testi che restano leggibili, campiture e tipi di
linea ancorati, scale non uniformi escono giusti da sé, perché a
disegnarli sono le funzioni di sempre. Vale per qualunque elemento, CAD o
BIM.

**Quando si disegna la pianta intera, come prima** (nel dubbio, sempre):
- qualcosa dipende da ciò che cambia e non cambia con esso (una porta nel
  muro, una quota agganciata, un'etichetta);
- qualcosa di disegnato vicino potrebbe cambiare disegno (un muro che si
  raccorda, un locale): per gli elementi BIM si controlla un margine
  attorno a dove erano e dove sono;
- cambia la numerazione automatica delle marche;
- un elemento viene tolto, o aggiunto in mezzo al modello (copie di muri);
- disegnati da soli, gli elementi cambiati non danno gli stessi tratti
  che avevano nel fondo (controllo di sicurezza);
- cambia il numero o il tipo dei tratti;
- è cambiata più di metà del disegno (lì la pianta intera è più rapida);
- la vista non è una pianta semplice (sezioni, prospetti, 3D, viste di
  dettaglio, pianta vista dall'alto, ombre).

In pratica: linee, polilinee, schizzi e testi di disegno, e gli elementi
BIM isolati (un pilastro lontano dal resto), usano il fondo; muri con
porte e muri raccordati usano la pianta intera, come prima.

**Interruttore:** nel pannello di diagnostica, "Pianta intera durante i
comandi (com'era prima di B-2)": acceso, tutto torna come prima di B-2.
Anche l'anteprima classica di B-1 lo spegne (senza l'anteprima separata
non c'è un fondo da usare).

**Conferma, Esc, Annulla, Ripeti, salvataggio:** non cambiano: il fondo
riguarda solo il disegno mostrato durante il comando; il modello e i
passi di annullamento sono gli stessi di B-1. Alla conferma il fondo si
butta e la pianta si disegna intera dal progetto confermato.

**Snap (B-S):** non cambiano: si raccolgono dal disegno come prima, che è
lo stesso.

## 2. Test

Ogni fotogramma controllato confronta il disegno mostrato con la pianta
intera del modello mostrato, costruita da zero, **tratto per tratto e
nello stesso ordine** (lo stesso controllo di B-0), e dice se è stato
fatto dal fondo: i test provano la strada nuova, non la vecchia.

Nel programma (`crates/creabim-app/src/p7b2_tests.rs`):
- 1 linea su 3 e 160 su 200 nella casa: Sposta, Ruota, Scala dal fondo,
  Specchia; confermati (poi Annulla e Ripeti) o abbandonati con Esc: a
  ogni fotogramma la pianta intera; ciò che si conferma è ciò che si
  vedeva;
- un muro della casa, un muro multistrato, il gruppo misto: pianta
  intera a ogni fotogramma, per le ragioni giuste (nella casa
  multistrato, piccola, il muro e quelli che lo seguono sono più di metà
  del disegno: regola "più di metà");
- una linea portata sopra ogni etichetta della pianta: le etichette si
  spostano come nella pianta intera;
- maniglia di una linea; copie con Ctrl durante Sposta (un fondo nuovo
  dopo ogni copia lasciata);
- una linea in un progetto BIM più grande (2 copie): dal fondo;
- con l'interruttore acceso, nessun fondo usato;
- OS-2 con il fondo (sezione 4).

Nella geometria (`crates/creabim-geom/src/recompose.rs`):
- il disegno diviso in due (fondo + passate finali) è il disegno intero,
  per tutte le piante della casa d'esempio e del progetto campione, con e
  senza raggi X;
- una linea spostata tre volte e una aggiunta: la pianta intera;
- un muro spostato: pianta intera;
- una quota agganciata a uno schizzo che si sposta: la quota segue, il
  disegno è la pianta intera;
- un pilastro isolato spostato (BIM): dal fondo, la pianta intera;
- un fondo che non corrisponde al progetto (strato di disegno cambiato di
  colore): non usato;
- 2.000 linee spostate insieme alla casa (più di metà dei tratti):
  pianta intera.

**Un errore dei test nuovi, trovato e corretto:** nella prima prova
dell'intera suite, otto test (sei di B-S, uno dell'indice dei
riferimenti, uno di B-2) fallivano, mentre da soli passavano. Causa: il
banco, quando misura, spegne per tutto il programma di test i controlli
dell'indice dei riferimenti, di cui quei test hanno bisogno; i test
nuovi di B-2 non dicevano di essere test e non misure (come fanno quelli
di B-0). Ora lo dicono; il programma non c'entrava.

**Test esistenti:** nessuno tolto o indebolito. Il disegno delle stanze
parte da un angolo che può cambiare da un'esecuzione all'altra (lo
stesso poligono): i test nuovi della geometria lo confrontano come fanno
già i banchi (`plan_canon`). Sezioni e viste 3D non si disegnano uguali
due volte già prima di B-2 (linee nascoste trovate in ordine non fisso):
per loro il test della divisione controlla il numero di tratti; B-2 non
le usa.

**Prove inverse** (codice rotto apposta, test che falliscono, codice
rimesso):

| Codice tolto | Test che fallisce |
|---|---|
| passate finali non rifatte | etichette attorno alla linea; linea spostata (geometria) |
| controllo di ciò che dipende da ciò che cambia | quota sullo schizzo |
| controllo "da soli come nel fondo" | fondo di un altro progetto |
| copie aggiunte in fondo | maniglia e copie con Ctrl; linea aggiunta (geometria) |
| regola "più di metà" | 2.000 linee spostate |
| controlli di dipendenze, marche e vicini insieme | muri (il controllo di sicurezza li manda comunque alla pianta intera) |
| tutti i controlli insieme | muri (resta il controllo del numero di tratti) |

## 3. Misure

Banco `bench_p7_b2_turns` (`p7b2_tests.rs`), Linux, solo CPU, profilo
`release` (le fasi precedenti usavano `fast`, che è `release` con
un'ottimizzazione del collegamento più leggera: i valori assoluti non si
confrontano con quelle tabelle, il prima/dopo sì). **Prima** e **B-2**
si alternano caso per caso nello stesso programma (l'interruttore "pianta
intera"), Snap attivi. Ogni esecuzione è controllata (non cronometrata)
contro la pianta intera, durante il comando e dopo la conferma.

Che cosa si misura:
- **inizio**: dal comando dato al primo fotogramma con l'anteprima (punti
  base compresi; con B-2 c'è dentro il disegno del fondo);
- **fotogramma**: ogni fotogramma mentre il disegno segue il cursore
  (tutto il programma: interfaccia, pianta, Snap, preparazione del
  disegno), mediana e 95° percentile su 30 fotogrammi;
- **conferma**: il clic che conferma (o lascia la copia, o rilascia la
  maniglia) e il fotogramma dopo.

Valori in ms, prima → B-2 (un giro; i casi della casa e "BIM 24: 1
linea" ripetuti, sotto). Dati grezzi:
[misure-grezze/p7-b2-turni.txt](misure-grezze/p7-b2-turni.txt).

| Caso | Elementi | Inizio | Fotogramma (mediana) | Fotogramma (p95) | Conferma |
|---|---|---|---|---|---|
| Sposta 1 linea su 10.000 | 10.640 | 216 → 200 | **122 → 49** | 150 → 65 | 192 → 104 |
| Sposta 160 linee su 10.000 | 10.640 | 212 → 192 | **115 → 43** | 122 → 69 | 204 → 116 |
| Sposta 640 linee su 10.000 | 10.640 | 208 → 200 | **115 → 50** | 120 → 75 | 186 → 117 |
| Sposta 1.000 linee su 10.000 | 10.640 | 214 → 214 | **117 → 51** | 140 → 53 | 189 → 118 |
| Sposta 10.000 linee su 10.000 | 10.640 | 303 → 276 | 145 → 139 (pianta intera) | 157 → 175 | 244 → 230 |
| Ruota 1 linea su 10.000 | 10.640 | 318 → 326 | **115 → 41** | 121 → 46 | 179 → 110 |
| Ruota 1.000 linee su 10.000 | 10.640 | 367 → 374 | **119 → 49** | 126 → 65 | 171 → 122 |
| Scala 1 linea su 10.000 | 10.640 | 162 → 147 | **108 → 43** | 120 → 50 | 178 → 108 |
| Scala 1.000 linee su 10.000 | 10.640 | 169 → 168 | **115 → 52** | 129 → 59 | 190 → 124 |
| Specchia 1 linea su 10.000 | 10.641 | 194 → 162 | **122 → 46** | 164 → 65 | 257 → 114 |
| Specchia 1.000 linee su 10.000 | 11.640 | 200 → 195 | **149 → 61** | 170 → 83 | 219 → 131 |
| Maniglia di 1 linea, 10.000 linee | 10.641 | 126 → 146 | **112 → 41** | 120 → 48 | 46 → 49 |
| Sposta con Ctrl (copie), 10.000 linee | 10.642 | 302 → 318 | **114 → 49** | 121 → 58 | 251 → 190 |
| Sposta 1 muro (casa) | 640 | 38 → 41 | 15 → 18 (vedi sotto) | 17 → 21 | 80 → 53 |
| Offset 1 muro (casa) | 646 | 36 → 33 | 23 → 24 | 24 → 24 | 87 → 58 |
| Sposta muri con aperture (casa) | 640 | 45 → 46 | 18 → 17 | 19 → 19 | 87 → 43 |
| Sposta 1 muro multistrato | 109 | 11 → 13 | 4 → 4 | 4 → 5 | 16 → 10 |
| Sposta gruppo misto (casa) | 640 | 46 → 46 | 18 → 19 | 19 → 20 | 49 → 48 |
| BIM 8 copie: 1 linea | 1.681 | 540 → 595 | **448 → 43** | 503 → 47 | 678 → 217 |
| BIM 8 copie: 1 muro | 1.680 | 207 → 210 | 460 → 456 | 501 → 509 | 658 → 626 |
| BIM 16 copie: 1 linea | 2.721 | 1.891 → 1.853 | **1.471 → 90** | 1.578 → 97 | 1.799 → 416 |
| BIM 16 copie: 1 muro | 2.720 | 428 → 457 | 1.486 → 1.525 | 1.642 → 1.761 | 1.958 → 1.864 |
| BIM 24 copie: 1 linea | 3.761 | 3.572 → 4.060 (vedi sotto) | **3.125 → 144** | 3.437 → 191 | 3.664 → 675 |
| BIM 24 copie: 1 muro | 3.760 | 658 → 659 | 3.184 → 3.116 | 3.461 → 3.303 | 3.577 → 3.558 |
| Con vista 3D accanto: 1 linea su 10.000 | 10.640 | 203 → 176 | **125 → 49** | 188 → 55 | 247 → 113 |
| Con vista 3D accanto: BIM 8, 1 linea | 1.681 | 630 → 662 | **467 → 52** | 526 → 70 | 722 → 251 |
| Con vista 3D accanto: BIM 8, 1 muro | 1.680 | 294 → 244 | 497 → 485 | 614 → 633 | 679 → 762 |

**Ripetizioni** (per i dubbi del primo giro):
- casa, tre giri: fotogramma "Sposta 1 muro" 17,9/19,0/20,0 prima,
  19,6/19,6/18,8 con B-2 (media 19,0 contro 19,3: rumore); così gli
  altri casi della casa (differenze sotto 1,5 ms, nei due sensi);
- BIM 24, 1 linea, due giri: inizio 3.731 → 3.744 e 3.648 → 3.605 ms
  (uguale: i 4.060 del primo giro erano rumore); fotogramma 3.106 →
  139 e 3.090 → 131 ms.

**Che cosa se ne ricava:**
- **Costo per fotogramma:** quando si spostano linee, schizzi, testi o
  elementi BIM isolati, da 2,3 a 2,8 volte più veloce in un progetto di
  10.000 linee; da 10 a 22 volte nei progetti BIM, dove disegnare la
  pianta intera costa di più. Il costo che resta (40-50 ms con 10.000
  linee) non è stato scomposto qui: comprende le passate finali sul
  disegno intero, la preparazione a schermo dei 10.000 tratti e gli
  Snap.
- **Costo iniziale:** uguale a prima (entro il rumore): il fondo prende
  il posto del disegno intero del primo fotogramma.
- **Costo della conferma:** più basso (il fotogramma del clic mostra
  ancora l'anteprima dal fondo); il fotogramma dopo disegna la pianta
  intera del progetto confermato, come prima.
- **Muri, aperture, gruppi misti:** pianta intera come prima, senza
  costo misurabile in più dai controlli. Per questi B-2 non porta
  guadagni: sono il terreno di B-3 (non iniziata).
- **Tutto il disegno spostato** (10.000 linee su 10.000): pianta intera
  (regola "più di metà"); prima della regola B-2 era più lento (155
  contro 139 ms), ora uguale.
- **Vista 3D accanto:** il guadagno in pianta resta uguale; il costo
  della vista 3D non cambia (è B-4).

## 4. OS-2: il ritardo di un fotogramma

**Che cos'è:** mentre il cursore si muove, la pianta mostra l'anteprima
del fotogramma prima; a mouse fermo, un fotogramma dopo, quella giusta.
È stato trovato in B-0 e registrato senza correggerlo.

**Causa (confermata leggendo il codice):** in ogni fotogramma il disegno
della pianta viene preso (`drawing_live`, in `app.rs`) **prima** che la
pianta legga il mouse e aggiorni l'anteprima del comando
(`planview::show`). Il disegno mostrato è quindi sempre quello
dell'anteprima precedente.

**Con B-2:** il ritardo resta di **un fotogramma**, né più né meno:
- il test di B-0 (`the_plan_follows_the_preview_one_frame_late`, un muro,
  pianta intera) passa invariato;
- un test nuovo (`made_from_the_fondo_the_plan_still_follows_a_frame_late`)
  prova lo stesso comportamento sulla strada nuova (una linea, pianta
  fatta dal fondo).

Poiché ogni fotogramma ora è più corto, il ritardo **in tempo** si
riduce nella stessa misura: con 1 linea tra 10.000, da circa 110 ms a
circa 45 ms.

**Non corretto:** correggerlo vuol dire spostare la lettura del mouse
prima del disegno, dentro la pianta, dove servono anche la selezione e
gli Snap: non è una modifica piccola e aprirebbe un fronte nuovo. Resta
registrato (OS-2) per una decisione dell'utente.

## 5. Ripristino indipendente

B-2 è in commit a sé. Per tornare a prima di B-2 senza toccare B-1 e B-S:
l'interruttore nel pannello di diagnostica (subito, senza ricompilare),
oppure annullare i commit di B-2.

## 6. Collaudo da fare sul PC dell'utente

Indispensabile (nessuna di queste cose si può provare qui):
1. **Fluidità con molte linee.** Un progetto con molte linee (per
   esempio un DXF importato): Sposta, Ruota, Scala e Specchia di una
   linea e di un gruppo di linee; trascinamento della maniglia di una
   linea; Sposta con Ctrl (copie). Il disegno deve seguire il cursore
   più fluido di prima.
2. **Uguale a prima.** Durante questi comandi, testi, quote, campiture,
   tipi di linea, colori e strati devono apparire esattamente come
   dopo la conferma; le etichette vicine si spostano come prima.
3. **Conferma, Esc, Ctrl+Z, Ctrl+Y, salvataggio** dopo questi comandi:
   come prima; dopo la conferma il disegno è quello che si vedeva.
4. **Muri, aperture, muri multistrato, gruppi misti:** Sposta e Ruota
   come prima (lì si usa ancora la pianta intera): nessun peggioramento.
5. **Pianta con vista 3D accanto**, OSNAP acceso: Sposta di una linea e
   di un muro, come al punto 1; gli Snap restano corretti (B-S).
6. **Interruttore** nel pannello di diagnostica, "Pianta intera durante
   i comandi": acceso, tutto come prima di B-2 (serve a confrontare se
   qualcosa sembra diverso).

Se qualcosa appare diverso: dire con quale comando, su quale elemento,
e se con l'interruttore acceso sparisce.

## 7. Esito del collaudo (6 dicembre)

Collaudo fatto dall'utente sul suo PC il 6 dicembre: **tutte e sette le
verifiche superate**.

- Anteprima di riferimento: `volumen-anteprima-20261206-0001-c338da2`.
  Il programma collaudato riporta il commit `c366c28`: è il commit di
  unione che la CI costruisce per la PR (c338da2 unito al ramo
  principale, 31de310). Verificato qui: `git diff c338da2 c366c28` è
  vuoto e 31de310 è già contenuto in c338da2, quindi i file sono
  identici.
- Rapporto archiviato:
  [rapporti-utente/20261206-100803-c366c28-collaudo-b2.txt](rapporti-utente/20261206-100803-c366c28-collaudo-b2.txt)
  (progetto con 7684 elementi di disegno e 6 muri; latenza interna
  mediana durante l'interazione 4,9 ms; nessuna ricostruzione completa
  della pianta registrata).
- Osservazione emersa durante il collaudo: durante lo zoom in pianta il
  disegno cambia visibilmente spessore e definizione. Non dipende da
  B-2 (esiste dal 20 novembre); è registrata come **DF-5** in
  [../difetti-prioritari.md](../difetti-prioritari.md), con l'analisi
  delle cause, e assegnata alla fase B-5.
