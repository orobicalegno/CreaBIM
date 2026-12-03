# Menu: sospetta regressione (3/12/2026)

L'utente segnala che, prima delle ottimizzazioni recenti, le tendine dei
menu si aprivano senza ritardi percepibili e che ora vanno sensibilmente
peggio. È trattata come **sospetta regressione, priorità alta**.

Autorizzati solo analisi, prove isolate, documentazione e regole
antiregressione. Nessuna modifica al funzionamento dei menu.

Dati:
- i quattro rapporti di formato 4 dell'utente (build `536f298` = merge
  di `9e6d328`), originali, in [rapporti-utente/](rapporti-utente/):
  - `20261203-081608-…-a` (barra dei menu);
  - `…-081651-…-b` (menu contestuale);
  - `…-081916-…-c` (suggerimenti);
  - `…-082048-…-d` (finestre e tavolozza);
- prove isolate e loro uscite in
  [prove/menu-ciclo-misure/](prove/menu-ciclo-misure/) e
  [misure-grezze/](misure-grezze/).

## Fase 1: cosa dicono i rapporti

### Fatti verificati

**Barra dei menu (rapporto a, 29,4 s, Windows 150%, WebView2):**
- 285 richieste di misura (`size`) dalle pagine e 289 ridimensionamenti
  del pannello del popup, ma solo 9 contenuti inviati al popup.
- Ridimensionamenti: 3.922 ms in tutto. Per ridimensionamento: mediana
  16 ms, p95 19 ms. Di questi, 3.193 ms sono **attesa** e 730 ms CPU.
  Quasi tutto il tempo è dunque nella chiamata a WebView2
  (`SetBounds`), non in Volumen.
- Nessuna delle 285 misure chieste è uguale a quella già in uso
  ("Misure chieste dalle pagine uguali a quella in uso: 0 su 285"):
  ogni richiesta chiede davvero una misura diversa.
- Le richieste arrivano a **raffiche, una per menu aperto**: 15
  raffiche, di solito 26-30 richieste ciascuna, in 0,4-0,9 s (strumento
  `prove/analisi-rapporti/pannelli_web.py`).
- In una raffica le richieste arrivano una per fotogramma, senza nessun
  input dell'utente, ogni 16-33 ms.
- La pagina misura da sé l'andata e ritorno di ogni `size` fino al suo
  fotogramma dopo il ridimensionamento: mediana 33,2 ms, p95 34,1 ms
  (267 valori). È lo stesso ritmo delle richieste: **ogni richiesta
  parte quando la precedente ha avuto risposta**. È un ciclo di
  retroazione: la pagina misura, Volumen ridimensiona, la pagina misura
  di nuovo, e così circa 28 volte per menu.

**Gli altri pannelli:**

| Prova | Richieste di misura | Raffiche (richieste per raffica) | Ridimensionamenti, tempo totale |
|---|---|---|---|
| a, barra dei menu | 285 | 15 (26-30, alcune 1-8) | 289, 3.922 ms |
| b, menu contestuale | 37 | 10 (1-6) | 44, 580 ms |
| c, suggerimenti | 10 | 3 (1-5) | 11, 138 ms |
| d, finestre e tavolozza | 28 | 8 (1-5) | 37, 424 ms |

Il ciclo lungo riguarda **solo i menu della barra in alto**, cioè quelli
con sottomenu a cascata. Menu contestuali, finestre e tavolozza hanno al
massimo qualche richiesta per apertura. La tavolozza ne chiede una a ogni
tasto per costruzione: la lista cambia. I suggerimenti li disegna
Volumen, non una pagina: il loro costo per fotogramma è basso.

**Nel codice** (lettura di `ui/app.js`):
- a ogni evento `resize` della pagina del popup, `placeCascade()` misura
  di nuovo il menu e, se la misura differisce dall'ultima inviata,
  manda `size`;
- Volumen ridimensiona il pannello (`WebUi::place`, pixel fisici
  arrotondati), il che produce un nuovo `resize` nella pagina.

È il percorso del ciclo.

**Prova isolata, Chromium a scala 1, 1,25 e 1,5**
([retroazione.js](prove/menu-ciclo-misure/retroazione.js), uscita in
[misure-grezze/menu-ciclo-misure-chromium.txt](misure-grezze/menu-ciclo-misure-chromium.txt)).
`naturalSize()` toglie larghezza, altezza massima e scorrimento prima di
misurare, ma **non l'altezza**, e il foglio di stile dà al menu
`height: 100%` del suo riquadro. Per questo la misura dell'altezza segue
l'altezza che il riquadro aveva dalla collocazione precedente:

| Riquadro portato a | Altezza chiesta |
|---|---|
| 735 px | 735 |
| 696 px | 696 |
| 696,5 px | 697 |

Il percorso di retroazione quindi **esiste**. In Chromium si ferma
subito: il riquadro H dà la richiesta H, e alla seconda volta nulla
cambia.

**Prova isolata del ciclo completo, Chromium**
([prova.js](prove/menu-ciclo-misure/prova.js)). La vera pagina del menu
sta in un riquadro che fa la parte di Volumen: `popup_size`, posizione,
arrotondamento ai pixel fisici, solo quando il rettangolo cambia. Prove
sui menu File, Edit, View, Create, Window, Help e Materials, fermi e col
puntatore sulle voci (sottomenu compresi), a scala 1, 1,25 e 1,5:
**1-2 richieste per menu**, nessun ciclo.

**Programma vero su Linux (Xvfb, WebKitGTK).** A scala 1: 16 richieste
in tutta la prova. A scala 2: 18 richieste per circa 16 aperture
([misure-grezze/menu-linux-xvfb-scala2-webkitgtk.txt](misure-grezze/menu-linux-xvfb-scala2-webkitgtk.txt)).
Nessun ciclo. **Su Linux il problema non si riproduce.** Questo non
dimostra che manchi su Windows: i 285 messaggi del rapporto sono reali.

### Ipotesi verificate in parte o da verificare

| Ipotesi | Stato |
|---|---|
| Ciclo di retroazione misura → `size` → ridimensionamento → `resize` → misura | **Verificata** dai rapporti (ritmo uguale all'andata e ritorno, nessuna misura ripetuta) e dal codice; il percorso esiste in Chromium |
| La misura non è "naturale" ma dipende dal riquadro precedente (`height: 100%` non tolto in `naturalSize`) | **Verificata** in Chromium; che sia ciò che fa variare la misura in WebView2 **non è verificato** |
| Le misure oscillano tra due valori | **Non verificata**. Il rapporto non registra i valori chiesti. 0 misure uguali a quella in uso esclude solo un'oscillazione con periodo 1 sulla stessa misura; la durata regolare (circa 28 giri) fa pensare più a una crescita a passi fino a un limite |
| Scala 150%, arrotondamenti tra pixel fisici e logici | **Non verificata**: in Chromium a 1,5 nessun ciclo. Resta possibile che la versione di WebView2 installata arrotondi bordi o posizioni in modo diverso |
| Barre di scorrimento, posizione dei sottomenu | **Non verificata**: il ciclo lungo si vede solo nei menu con sottomenu a cascata, che è un indizio. I menu provati in Chromium non scorrono |
| La nuova diagnostica influenza il comportamento | **Improbabile, non esclusa**. Il ciclo è nella logica della pagina, che la diagnostica non tocca (registra solo i tempi, non manda misure). Con la diagnostica accesa, la pagina manda un messaggio `diag` al secondo che non chiede fotogrammi, e Volumen cronometra ogni chiamata (0,66 µs). Si esclude solo con una prova a diagnostica spenta (fase 2) |
| Menu contestuali, suggerimenti, finestre | **Verificato**: interessati poco (1-6 richieste per apertura) |

## Fase 2: ricerca della regressione

### Cosa è cambiato nel codice dei menu

Tra `6f6f94f` (26/11) e `9e6d328` (2/12):
- `ui/app.js` è cambiato **solo** per la misura della latenza della
  diagnostica di formato 4 (`faefaff`). `placeCascade`, `naturalSize`,
  `reportSize` e i gestori di `resize` sono identici;
- in Rust, il dimensionamento e la collocazione dei popup
  (`toggle_popup`, `popup_size`, il gestore di `size`, `WebUi::place`,
  `show_popup`, `hide_popup`) sono identici, salvo i conteggi della
  diagnostica;
- l'invio dei contenuti è stato spostato in `webui::Sent` (`f3dc265`,
  stesso comportamento) e reso a versioni per la colonna di sinistra
  (`8f29b9e`, W-2). Questo non tocca il popup, che resta inviato come
  prima.

Nessun commit dell'intervallo cambia visibilmente il dimensionamento dei
menu. Due possibilità restano aperte:
1. **una regressione di Volumen meno diretta**, per esempio un cambio
   nel ritmo dei fotogrammi o del lavoro per fotogramma che rende più
   costoso o più visibile un ciclo già presente;
2. **un cambiamento fuori dal codice**: il WebView2 Runtime di Windows
   si aggiorna da solo (canale Evergreen). Una versione nuova potrebbe
   arrotondare in modo diverso e rompere il punto fisso che in Chromium
   tiene fermo il ciclo.

### Perché non c'è `git bisect`

Serve un criterio che distingua una versione buona da una cattiva.
Sulle macchine di sviluppo (Linux, Chromium di Playwright, WebKitGTK)
nessuna versione mostra il ciclo: un bisect qui darebbe "buono"
dappertutto, e non avrebbe senso.

### Confronto controllato sul PC Windows (da eseguire)

Si usano le copie permanenti già pubblicate:

| Versione | Copia permanente | Diagnostica |
|---|---|---|
| 6f6f94f (26/11) | `volumen-anteprima-20261126-1110-6f6f94f` | nessuna |
| 3d42c70 (28/11) | `volumen-anteprima-20261128-1104-3d42c70` | formato 1 |
| b7d7322 (1/12) | `volumen-anteprima-20261201-1033-b7d7322` | formato 2 |
| c31149e (1/12) | `volumen-anteprima-20261201-1920-c31149e` | formato 3 |
| aff7e2c (2/12) | `volumen-anteprima-20261202-1406-aff7e2c` | formato 3 |
| 9e6d328 (2/12) | `volumen-anteprima-20261202-2002-9e6d328` | formato 4 |

Condizioni identiche per tutte:
- stesso PC, alimentazione collegata;
- scala di Windows 150%;
- finestra di Volumen massimizzata;
- altri programmi chiusi;
- progetto Starter house (File › New project › Starter house, oppure il
  pulsante della diagnostica dove c'è).

Annotare una volta la versione del **WebView2 Runtime**: Impostazioni ›
App › App installate › "Microsoft Edge WebView2 Runtime".

Per ogni versione, nello stesso ordine:
1. **Prova percepita, diagnostica chiusa:**
   - clic su File;
   - scorrere piano sui menu fino a Help e tornare;
   - aprire View › Render e View › Camera;
   - Esc.

   Voto da 1 (immediato) a 5 (molto in ritardo). Se possibile, filmare
   la stessa sequenza col telefono al rallentatore (120 o 240 fotogrammi
   al secondo), sempre dalla stessa distanza.
2. **Prova misurata** (da 3d42c70 in poi, che hanno la diagnostica):
   Help › Performance diagnostics › Record 30 s, poi la stessa sequenza
   ripetuta fino alla fine; mandare il rapporto.

Come si legge:
- nei formati 1-3 il ciclo lascia una firma: raffiche di fotogrammi
  senza input, a 16-33 ms l'uno dall'altro, con "Menu e barre" a 7-20 ms,
  dopo ogni apertura. `pannelli_web.py` le elenca per ogni formato;
- nel formato 4 si contano direttamente le richieste di misura per
  raffica.

Esito atteso:
- **6f6f94f veloce e 9e6d328 lento, oggi, sullo stesso PC:** regressione
  di Volumen. Le versioni intermedie dicono in quale intervallo è
  entrata, e lì si potrà fare un bisect sulle copie permanenti;
- **tutte lente allo stesso modo:** il cambiamento è fuori dal codice
  (WebView2, driver, Windows). Il ciclo era latente ed è emerso ora: va
  corretto comunque;
- **lente solo con la diagnostica aperta:** effetto della diagnostica.

## Fase 3: prevenzione

### Perché i test non l'hanno intercettato

- I banchi misurano il lavoro di Volumen per fotogramma (stati dei
  pannelli, serializzazione) ma **non le pagine web**. La CI non ha
  WebView2 con una finestra, e nei test non c'è nessun popup vero.
- Nessun test controlla che la misura chiesta da una pagina sia
  **stabile**, cioè che collocarla alla misura chiesta non produca una
  richiesta diversa.
- I collaudi sul PC dell'utente erano tutti su Sposta, rotazione e
  trascinamento: i menu venivano aperti prima di premere Record. Nei
  rapporti precedenti al 2/12 pomeriggio non si trova la firma di
  un'apertura di menu registrata.
- Mancava una regola esplicita: un'ottimizzazione si valuta su tutto il
  programma, non solo sulla parte che migliora (ora in CLAUDE.md).

### Verifiche proposte (permanenti)

**Automatizzabili in CI (Linux, senza GPU):**

| Verifica | Come | Soglia |
|---|---|---|
| Stabilità della misura dei menu | la pagina vera in Chromium (Playwright), ogni menu e sottomenu, scala 1, 1,25, 1,5, 1,75; Volumen simulato come in `prova.js`; più la variante di `retroazione.js` col riquadro spostato di ±0,33 e ±0,67 px, come farebbero altri arrotondamenti | al massimo 2 richieste per apertura; una seconda collocazione alla misura chiesta non produce richieste |
| Apertura e chiusura dei menu, sottomenu, menu contestuale, tavolozza, finestre | stessa base, con conteggio dei messaggi e dei ridimensionamenti | numero di messaggi per apertura entro una soglia per tipo |
| Lavoro di Volumen per fotogramma: menu, colonne, selezione, snap, zoom, pan, Sposta, mouse fermo, piccolo, medio, grande | i banchi esistenti (`bench_*`) più un banco "menu aperto" con gli stati dei popup | regressione oltre il 15% rispetto alla misura di riferimento salvata = da spiegare prima di pubblicare |
| Comportamento a mouse fermo | `still_preview`, `bench_move_still_and_typed` (esistono) | 0 aggiornamenti del modello, app a riposo |
| Equivalenza dei disegni e del modello | test esistenti | identità |

**Solo su un vero PC Windows (GPU, WebView2, scala 150%):** collaudo a
ogni anteprima che tocca interfaccia, pannelli o prestazioni, con la
diagnostica di formato 4. Cinque prove brevi, ciascuna con soglie:
- **menu** (barra e sottomenu): richieste di misura per apertura ≤ 3;
  ridimensionamenti per apertura ≤ 3;
- **menu contestuale e suggerimenti:** come sopra;
- **finestre e tavolozza:** latenza della pagina p95 ≤ 20 ms;
- **Sposta** (640 linee, muri, casa + 10.000);
- **pan e zoom, 3D:** FPS e latenza confrontati con l'anteprima
  precedente.

A questo si aggiunge la valutazione percepita dell'utente, che resta
decisiva.

## Correzione proposta (circoscritta, non applicata)

1. In `naturalSize()` togliere anche l'altezza (`height`, `min-height`)
   durante la misura, così che la misura del menu non dipenda dal
   riquadro precedente. È la causa strutturale verificata in Chromium:
   il percorso di retroazione sparisce.
2. In `placeCascade()` e `reportSize()`: non chiedere una misura nuova
   per differenze sotto 1 px, ma chiederla sempre quando cambia il
   contenuto.
3. Lato Volumen (`"size"` in `shell.rs`): ignorare richieste entro 1 px
   da quella in uso, come seconda difesa.
4. Test permanente: le prove di stabilità qui sopra, che **oggi devono
   fallire** su `retroazione.js` (696,5 → 697) e passare dopo la
   correzione.

Prima di correggere servono, per non procedere alla cieca:
- **i valori delle misure chieste.** Un'aggiunta alla diagnostica (le
  misure `w`, `h`, `lx` di ogni richiesta, la misura della finestra
  della pagina, `devicePixelRatio` e la versione di WebView2 dal suo
  user agent) direbbe se crescono a passi, se oscillano e di quanto.
  Anche questa è una modifica del codice della diagnostica: da
  autorizzare;
- **il confronto della fase 2** sul PC Windows.
