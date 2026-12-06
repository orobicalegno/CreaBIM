# Formati dei rapporti di diagnostica

Ogni rapporto dal 1/12/2026 ha in testa la riga `Formato del rapporto: N` (2 dal 1/12, 3 dal 2/12, 4 e 5 dal 3/12, 6 dal 5/12/2026).
I rapporti senza quella riga sono di formato 1 (anteprime da 3d42c70 a
0df182a, cioè quelli in [rapporti-utente/](rapporti-utente/)). Restano
validi: questa pagina dice come confrontarli.

## Cosa è cambiato nel formato 6 (5/12/2026): i clic (DF-1)

Tutto il formato 5 resta. Si aggiunge il blocco **[Clic]**, per la
diagnosi del difetto DF-1 ([../difetti-prioritari.md](../difetti-prioritari.md)):
una riga per ogni pressione e ogni rilascio del tasto sinistro, con
- l'istante, il fotogramma e quanto è durato il fotogramma prima;
- dove il tasto è stato premuto o rilasciato (punti di Volumen);
- la fase e il comando;
- il **punto Snap mostrato nel fotogramma prima** (quello che si vedeva
  quando si è cliccato): tipo, posizione e distanza dal tasto;
- il punto Snap mostrato nel fotogramma stesso (disegnato dopo il clic);
- la posizione del cursore letta dal fotogramma;
- per i rilasci, se egui l'ha contato come clic (egui non conta un clic se
  tra pressione e rilascio il mouse si sposta più di 6 punti o passano più
  di 0,8 s);
- se lo **stato del comando è cambiato** in quel fotogramma o nel
  successivo ("preso"). Lo stato è un'impronta di: passi annullabili, fase
  e punti del comando Sposta/Ruota/…, punto in sospeso di muri e linee,
  ultimo punto preso, punti di un comando in corso, selezione,
  trascinamento di maniglie.

In fondo un **riepilogo**: pressioni, rilasci, clic contati da egui,
clic senza effetto sul comando, e quanti di questi sono stati seguiti
entro 2 s da un altro clic a meno di 12 punti che invece è stato preso
("secondo clic necessario"). È il numero che misura DF-1.

Dalla correzione di DF-1 (5/12, punto preso alla pressione) un clic
conta come preso se lo stato del comando cambia alla pressione **o** al
rilascio: prima contava solo il rilascio. Nei rapporti fatti prima della
correzione (per esempio quello delle 13:11 del 5/12) le due regole danno
lo stesso risultato, perché i comandi prendevano il punto al rilascio.
La riga del riepilogo dice ora "clic (pressione e rilascio) senza
cambiamento del comando" invece di "rilasci senza cambiamento del
comando". Il numero di formato resta 6.

Limiti: un rilascio "senza effetto" può essere normale (per esempio un
clic nel vuoto con lo strumento Seleziona e nulla selezionato); conta il
confronto con il comando in corso. Il punto acquisito in coordinate del
modello non è nel rapporto: si vede dal cambiamento di stato e dal punto
Snap mostrato.

## Cosa è cambiato nel formato 5 (3/12/2026): le misure dei menu

Tutto il formato 4 resta, colonne comprese. Si aggiunge il blocco
**[Misure dei menu]**:
- **Motore delle pagine:** le sole parole di versione dello user agent
  (per WebView2 `Edg/…` e `Chrome/…`). Nessun altro dato.
- **Una riga per sequenza:** richieste dello stesso menu a meno di
  100 ms l'una dall'altra. Per ogni sequenza:
  - quante richieste e per quali cause;
  - l'andamento di larghezza, altezza e spostamento a sinistra: *ferma*,
    *cresce da … a … (n passi di …)*, *cala*, *oscilla tra … e …*,
    *irregolare*;
  - quante richieste avevano barre di scorrimento;
  - la finestra della pagina all'inizio e alla fine;
  - la scala.
- **Ogni richiesta**, con:
  - menu e sottomenu aperti (`menu:View > Render`);
  - causa:
    - `contenuto`: menu disegnato di nuovo;
    - `sottomenu`;
    - `resize`: Volumen ha ridimensionato la pagina;
    - `tavolozza`;
    - `finestra`;
    - `altro`;
  - misura chiesta prima;
  - misura chiesta ora, e prima dell'arrotondamento;
  - misure naturali di ogni riquadro e loro posizione;
  - barre di scorrimento;
  - finestra della pagina (`innerWidth`/`innerHeight` e
    `clientWidth`/`clientHeight`);
  - `devicePixelRatio`;
  - misura del popup in Volumen al momento della richiesta.
- **Ogni collocazione del popup:** in punti e in pixel fisici, come li
  riceve WebView2 (arrotondati), con la scala e il resto
  dell'arrotondamento.

La pagina aggiunge i dettagli al messaggio `size` solo con la diagnostica
accesa. Spenta, il messaggio è identico a prima. Provato in Chromium: i
messaggi senza dettagli sono uguali carattere per carattere.

`pannelli_web.py` legge i rapporti di formato 5 come quelli di formato 4.

## Cosa è cambiato nel formato 4 (3/12/2026): i pannelli web

Tutto ciò che c'era nel formato 3 resta, con gli stessi nomi e lo
stesso calcolo. Si aggiungono:

1. **Tre blocchi nuovi**, prima della tabella dei fotogrammi.
   - **[Pannelli web: menu, barre, finestre].** "Menu e barre"
     (`web_panels`) diviso in parti, ognuna col tempo e col tempo CPU del
     thread di Volumen. Attesa = tempo meno CPU: è il tempo passato ad
     aspettare WebView2 (Windows) o WebKitGTK (Linux), o il sistema.
     | Parte | Cosa misura |
     |---|---|
     | `web: pump` | eventi delle pagine elaborati da Volumen: solo Linux (GTK), su Windows nulla |
     | `web: messages` | ricezione e gestione dei messaggi delle pagine |
     | `web: menu build` | costruzione del contenuto di menu e finestre |
     | `web: serialize` | scrittura in testo JSON e confronto con l'ultimo inviato |
     | `web: send` | invio dei contenuti e degli script alle pagine |
     | `web: move` | un pannello spostato, stessa misura |
     | `web: resize` | un pannello che cambia misura |
     | `web: show` | chiusura di un popup (svuotarne la pagina; lo spostamento è in `move`/`resize`) |
     | `web: focus` | focus dato a un pannello o restituito alle viste |
     Poi:
     - il **resto non diviso in parti** (Menu e barre meno le parti, la
       barra in alto e la colonna di sinistra);
     - i **conteggi**:
       - messaggi ricevuti per tipo (`size`, `tip`, `popup`, `act`…);
       - contenuti inviati per pannello;
       - **contenuti non inviati perché identici** all'ultimo inviato;
       - script;
       - pannelli spostati e ridimensionati, e richieste con posizione e
         misura già in uso;
       - **misure chieste dalle pagine uguali a quella in uso**;
       - focus;
     - i fotogrammi con un **popup aperto, per tipo**: menu della barra,
       menu contestuale, colonna ripiegata, tavolozza, finestra di
       dialogo, aiuto rapido, altri menu. Anche i **suggerimenti**
       (tooltip) delle pagine. Per ognuno, "Menu e barre" per fotogramma.
   - **[Cause dei fotogrammi].** Chi ha chiesto ogni fotogramma, dalle
     richieste che egui registra (file e riga di ogni chiamata), e se
     almeno una era **immediata**:
     - input sulla finestra di Volumen;
     - messaggio di una pagina;
     - richiesta immediata di Volumen, di egui o del pannello della
       diagnostica;
     - seconda passata di egui (il fotogramma in più che egui fa sempre
       dopo una richiesta immediata);
     - richiesta ritardata (un timer: salvataggio automatico, pannello
       della diagnostica, attesa di un suggerimento, su Linux il ciclo
       GTK).

     egui non dice quale richiesta fosse quella immediata. Le chiamate
     viste chiedere solo fotogrammi ritardati non vengono contate come
     immediate. L'elenco delle richieste per file e riga resta nel
     rapporto, per controllo.
   - **[Latenza misurata nelle pagine].** Solo con la diagnostica accesa,
     le pagine misurano sul loro orologio due cose:
     - **locale**: dall'input ricevuto dalla pagina (mouse, tastiera,
       rotellina) al suo fotogramma successivo;
     - **andata e ritorno**: da un messaggio a Volumen al fotogramma
       della pagina dopo la risposta (un contenuto nuovo; per `size`, il
       ridimensionamento della pagina).

     Non misurano: i messaggi senza risposta propria (`tip`, `focus`,
     `ready`) e le risposte arrivate dopo oltre 3 s. La luce sul
     monitor arriva dopo questi tempi. Le misure viaggiano in un
     messaggio `diag` circa una volta al secondo, che non chiede
     fotogrammi.
   - **Verifica del tempo CPU** su quel computer: 5 ms di calcolo e 5 ms
     di attesa, misurati. Su Linux il tempo CPU del thread è esatto. Su
     Windows è stimato dai cicli del thread (`QueryThreadCycleTime`)
     tarati sull'orologio del processore: se la verifica non torna, CPU
     e attesa delle parti non sono affidabili, mentre i tempi sì.
2. **Due colonne in fondo** alla tabella dei fotogrammi:
   - `causa`: per esempio `input+pagina web:webui.rs:245`, oppure
     `ritardata+…`;
   - `latenze_pagina_ms`: per esempio `locale 12.0 popup 133.0`.

   Le prime 14 colonne sono quelle del formato 3: gli script esistenti le
   leggono come prima.

**Costo.** Con la diagnostica spenta, ogni chiamata nuova fa una lettura
atomica e niente altro. Le pagine non misurano nulla finché Volumen non
dice loro che la diagnostica è accesa. Le misure del costo sono in
`bench_tests::bench_diagnostics_per_call` e in
[misure-grezze/diagnostica-formato-4-costo.txt](misure-grezze/diagnostica-formato-4-costo.txt).

**Strumento:** `python3 prove/analisi-rapporti/pannelli_web.py
rapporto.txt` legge i rapporti dal formato 1 al 4. Per tutti dà "Menu e
barre" con e senza input e le raffiche di fotogrammi senza input. Per il
formato 4 aggiunge parti, conteggi, cause e latenze, rifatti dalla
tabella dei fotogrammi.

## Cosa è cambiato nel formato 3 (2/12/2026)

Solo la fase di alcuni fotogrammi:
- **Sposta (o Ruota, Scala, Duplica) scelto da un pulsante, in attesa che
  il puntatore entri in una vista** (lo stato `armed`): nel formato 2
  risultava "trascinamento" (comando Select, 0 selezionati); ora è
  **comando in attesa**, col nome del comando. Nelle prove dell'utente del
  1/12 erano 110 e 142 fotogrammi (circa 2,5 s), che abbassavano gli FPS
  del trascinamento nel riepilogo (44,8 invece di 43,7; 32,1 invece di
  28,0).
- **Una selezione a finestra mentre si trascina** ora è trascinamento
  (comando Select): qualcosa segue il mouse.

Tutto il resto, colonne comprese, è come nel formato 2. Per confrontare un
rapporto di formato 2 col formato 3: `python3
prove/analisi-rapporti/trascinamento_di_sposta.py rapporto.txt` dà il
trascinamento del solo Sposta in tutti e due, contando come il formato 3.
Il test `bench_tests::the_diagnostics_give_every_command_its_phases`
controlla le fasi di Sposta (dal pulsante, con e senza selezione), Ruota,
disegno di un muro, trascinamento di una maniglia, Duplica e selezione a
finestra.

## Cosa è cambiato nel formato 2

| Voce | Formato 1 | Formato 2 |
|---|---|---|
| FPS | 1000 / mediana del tempo tra fotogrammi di **tutta** l'interazione: selezione, Sposta e quello che viene dopo, mescolati | **Per fase.** Gli FPS reali di una fase = (fotogrammi − 1) / durata, su ogni tratto continuo della fase. Il valore del formato 1 resta nella sezione "Tutta l'interazione, fasi mescolate", con lo stesso calcolo |
| Fasi | non c'erano | ogni fotogramma ha la sua: **fuori comando**, **comando in attesa** (Sposta prima del punto base), **avvio del trascinamento** (il clic del punto base), **trascinamento** (qualcosa segue il mouse: Sposta, Ruota, maniglie, un muro o una linea in disegno), **conclusione** (il clic che posa, oppure Esc). Il trascinamento distingue mouse in movimento e mouse fermo |
| OSNAP, selezionati, comando | solo alla **fine** della registrazione | per **ogni** fotogramma (colonne `fase;osnap;selezionati;comando`); il riepilogo dice quanti fotogrammi di trascinamento avevano OSNAP acceso o spento, quanti elementi erano selezionati e quali comandi erano attivi. Le sezioni "Progetto" e "Impostazioni" restano lette alla fine, e ora lo dicono |
| "Pannello proprietà [frame: properties on]" | **etichetta sbagliata**: quel cronometro va dall'inizio della colonna di destra alla fine del fotogramma, e comprende le viste | non c'è più. **Colonna di destra** [right column] = `frame: properties on` − `frame: areas on`: intestazione, azioni e scheda. **Proprietà: solo il contenuto della scheda** [properties] |
| Altre sezioni | — | aggiunte: vista 2D (`planview::show`), menu e barre (`web_panels`), colonna di sinistra (`left_state`) |
| Sezioni | su tutta l'interazione | prima **solo il trascinamento col mouse in movimento**, poi tutta l'interazione come nel formato 1 |

Le colonne del formato 1 nella tabella dei fotogrammi restano al loro
posto (le prime dieci): gli script di
[prove/analisi-rapporti/](prove/analisi-rapporti/) leggono entrambi i formati.

## Come confrontare un rapporto di formato 2 con uno di formato 1

- **Latenza interna e FPS del trascinamento:** nel formato 1 si ricavano
  con `python3 prove/analisi-rapporti/fps_del_trascinamento.py
  rapporto.txt`, che isola i fotogrammi con la modifica provvisoria. Nel
  formato 2 sono nella riga "trascinamento" della sezione [Fasi]. È lo
  stesso calcolo; il formato 2 conta anche i trascinamenti senza modifica
  del modello (un muro in disegno).
- **Colonna di destra:** nel formato 1 si ottiene sottraendo, per ogni
  fotogramma, `frame: areas on` da `frame: properties on` (lo fa
  `prove/analisi-rapporti/tutte_le_sezioni.py`).
- **FPS "durante l'interazione" del formato 1:** nel formato 2 sono nella
  sezione "Tutta l'interazione, fasi mescolate", con lo stesso nome del
  metodo. Non vanno confrontati con gli FPS del trascinamento.

## Limiti noti

- Il primo fotogramma registrato dopo aver acceso la diagnostica non ha un
  fotogramma precedente: se il trascinamento era già in corso risulta
  "avvio del trascinamento". Conviene accendere la diagnostica e premere
  Registra **prima** di cominciare il comando, come dice
  [collaudo.md](collaudo.md).
- I fotogrammi che il pannello chiede ogni mezzo secondo mentre registra
  non hanno input: risultano "fuori comando", non sono interazione, e non
  entrano nelle statistiche.
