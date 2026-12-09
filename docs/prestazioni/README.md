# Prestazioni interattive di Volumen

**Priorità strategica (decisa il 28/11/2026):** fluidità, immediatezza,
precisione e sensazione di controllo del disegno, al livello di AutoCAD.
Le nuove funzionalità non indispensabili restano sospese; le correzioni che
riguardano l'integrità dei progetti mantengono la precedenza.

Versione di riferimento prima della diagnostica: **6f6f94f**.

**Roadmap di ottimizzazione generale del motore: conclusa il 9 dicembre 2026.**
- Il collaudo finale è stato superato: le sette verifiche obbligatorie sul PC dell'utente.
- È stata pubblicata **Volumen 1.0.0 stabile** (tag `stabile-volumen-1.0.0`, commit 9ee032f, solo Windows): [../stabile-1.0.0/README.md](../stabile-1.0.0/README.md).
- Non sono previste altre ottimizzazioni senza una nuova autorizzazione. La fase successiva sarà proposta dall'utente: filosofia progettuale di Volumen, poi comandi fondamentali CAD e BIM.

| File | Cosa contiene |
|---|---|
| [analisi.md](analisi.md) | L'analisi completa del percorso mouse → modello → schermo, con le misure (le righe sbagliate sono segnate) |
| [collaudo.md](collaudo.md) | La prova della fluidità sul proprio PC, passo per passo, con la diagnostica |
| [analisi-2-selezioni.md](analisi-2-selezioni.md) | Analisi dei rapporti dell'utente (160 e 640 linee), cause con selezioni grandi, correzioni alla diagnostica, piano incrementale |
| [rapporti-utente/](rapporti-utente/) | I rapporti di diagnostica registrati dall'utente, originali |
| [p3-w-risultati.md](p3-w-risultati.md) | P-3 (mouse fermo), W-1, W-2, W-3 (colonna di sinistra e pannelli web): cause, correzioni, prima e dopo, test e guasti intenzionali |
| [menu-regressione-analisi.md](menu-regressione-analisi.md) | Menu più lenti (3/12/2026): ciclo di misura e ridimensionamento nei rapporti dell'utente, prove isolate, confronto tra versioni da fare su Windows, verifiche antiregressione proposte, correzione proposta |
| [p7-piano.md](p7-piano.md) | Piano di P-7, aggiornato il 5/12: fase A (A1, A2 fatte), fase B da approvare: anteprima separata dalla modifica del modello, comune a CAD e BIM, 2D e 3D; snap senza riferimenti obsoleti; fasi B-0…B-5, test, rischi, decisioni |
| [p7-b0-risultati.md](p7-b0-risultati.md) | P-7 fase B-0 (5/12): DF-2 corretto, diagnosi di DF-1 nel banco, rapporto di diagnostica formato 6, test di riferimento, DF-3 e DF-4 trovati; completamento di B-0: verifica di equivalenza, calcolo di *T*, R5, banchi nuovi, OS-1 e OS-2 |
| [p7-b1-risultati.md](p7-b1-risultati.md) | P-7 fase B-1 (5/12): l'anteprima dei comandi fuori dal progetto, interruttore "anteprima classica", test R6/E2, misure prima e dopo |
| [p7-bs-risultati.md](p7-bs-risultati.md) | P-7 fase B-S (5/12): Snap fermi e mobili in pianta e 3D, correzione di DF-4, test di equivalenza, misure prima e dopo a turni, scostamento di B-1 ricontrollato |
| [p7-b2-risultati.md](p7-b2-risultati.md) | P-7 fase B-2 (5/12): la pianta rifatta solo dove cambia durante comandi e maniglie (fondo + elementi cambiati), uguale alla pianta intera; misure prima e dopo a turni; verifica di OS-2; **collaudata** con esito positivo il 6/12 |
| [p7-b3-risultati.md](p7-b3-risultati.md) | P-7 fase B-3 (6/12, **collaudata**): muri, aperture, stanze, quote ridisegnati con ciò che sta loro vicino durante comandi e maniglie, uguale alla pianta intera; prove inverse; misure prima e dopo su BIM 8/16/24 |
| [p7-b4-risultati.md](p7-b4-risultati.md) | P-7 fase B-4 (6/12, **collaudata**): vista 3D durante comandi e maniglie con i soli pezzi di ciò che la modifica tocca, calcolati in sottofondo, uguale alla scena intera bit per bit; prove inverse; misure CPU e dati alla GPU su BIM 8/16/24 |
| [p7-b5-risultati.md](p7-b5-risultati.md) | P-7 fase B-5 (6/12, **collaudata** il 7/12): linee, campiture e retini della pianta tenuti sulla scheda grafica, zoom e pan senza rifare nulla; correzione di DF-5 (ogni fotogramma in movimento uguale a quello a vista ferma); equivalenza con egui triangolo per triangolo, shader provato su scheda software; misure a turni prima/spento/acceso |
| [p6-risultati.md](p6-risultati.md) | P-6 (7/12, **collaudata** il 7/12): la pianta mostra l'anteprima del fotogramma in cui il cursore si muove (OS-2 corretto), il 3D parte nello stesso fotogramma; coda dei fotogrammi verificata (1, non 2: analisi corretta); misure CPU, interfaccia, geometria e latenza tenute distinte; test, prove inverse, elenco di collaudo |
| [cg1-risultati.md](cg1-risultati.md) | CG-1 (7/12, **collaudata** il 7/12): linee di giunzione residue in White Model e Maquette; due cause nella ricerca delle giunzioni, correzione, test, prove inverse, immagini prima/dopo ([prove/cg1/](prove/cg1/)), misure |
| [collaudo-finale-motore.md](collaudo-finale-motore.md) | Piano di collaudo finale del motore (7/12; parte eseguibile qui **fatta** il 7/12, resta la checklist sul PC): difetti bloccanti e non bloccanti, limiti di prestazione noti, questioni dei singoli comandi, configurazioni grafiche |
| [collaudo-finale-esito.md](collaudo-finale-esito.md) | Collaudo finale del motore, esito delle verifiche fatte qui su 9ee032f (7/12): Snap e clic, salvataggio durante i comandi, integrità, compatibilità con i file del 23/11 e 26/11, coerenza di viste, fogli e PDF, prestazioni; criticità classificate; checklist conclusiva per il PC |
| [../stabile-1.0.0/README.md](../stabile-1.0.0/README.md) | Volumen 1.0.0 stabile (9/12): pubblicazione, impronte, verifiche dopo la pubblicazione, collaudi, limiti, configurazioni non verificate, ripristino, materiale conservato |
| [riepilogo-misure.md](riepilogo-misure.md) | Tutte le misure della roadmap (28/11–7/12) in un posto solo, separate fra ambiente di sviluppo e PC dell'utente |
| [piano-consolidamento-stabile.md](piano-consolidamento-stabile.md) | Proposta (non eseguita) per la versione stabile: commit e tag, pacchetto Windows con impronte, test, compatibilità, limiti, ritorno alla stabile |
| [p7a-risultati.md](p7a-risultati.md) | P-7 fase A, interventi A1 (contorni dei controsoffitti) e A2 (pacchetto stili Standard): costo confermato, prima e dopo su tutti i banchi, test |
| [p5-risultati.md](p5-risultati.md) | P-5, OSNAP spento (conclusa): elaborazioni degli snap rimaste e misurate, snap 3D non raccolti, test, prima e dopo, collaudo dell'utente del 5/12 |
| [../difetti-prioritari.md](../difetti-prioritari.md) | Difetti funzionali prioritari: DF-1, a volte due clic per acquisire un punto Snap (diagnosi B-0); DF-2, salvataggio automatico durante un comando (corretto); DF-3, salvataggio manuale durante un comando; DF-4, Snap obsoleto dei muri che seguono |
| [d1-p2-p4-risultati.md](d1-p2-p4-risultati.md) | Correzione della diagnostica, P-2 e P-4: prima e dopo; analisi di menu, barre e colonna di sinistra, con proposte |
| [p0-p1-risultati.md](p0-p1-risultati.md) | Risultati di P-0 e P-1: prima e dopo, sezione per sezione, memoria e costi dell'indice, cause nuove |
| [diagnostica-formati.md](diagnostica-formati.md) | Formati 1, 2 e 3 dei rapporti: cosa è cambiato e come confrontarli |
| [misure-grezze/](misure-grezze/) | Le uscite dei banchi di prova e i contatori `Perf` raccolti |
| [prove/banco-prova-analisi.rs](prove/banco-prova-analisi.rs) | Il banco usato per l'analisi (storico; quello permanente è in `crates/creabim-app/src/bench_tests.rs`) |
| [prove/modifiche-diagnostiche-solo-copia-isolata.diff](prove/modifiche-diagnostiche-solo-copia-isolata.diff) | Le modifiche fatte **solo in una copia isolata** per isolare le cause; mai nel programma |

## Le conclusioni

### Confermate con misure

- **C-7, la più grave con gruppi di linee:**
  - `Modal::snap_exclude` (`modal.rs`) chiama `Model::dependents`, che
    scorre tutto il modello, per ogni elemento selezionato, a ogni
    fotogramma di Sposta;
  - con 10.000 linee in pianta: 1.000 spostate costano circa 380 ms per
    fotogramma, 10.000 spostate 2,2–2,4 s;
  - calcolando l'esclusione una volta sola (prova isolata) i tempi
    scendono a 180 ms e 370–560 ms;
  - durante il movimento gli snap sono già congelati, quindi l'esclusione
    non cambia mai.
- **C-1:** la pianta viene ricostruita per intero a ogni fotogramma di
  Sposta o di un trascinamento: 13–19 ms (casa di esempio), 120–140 ms con
  10.000 linee. Il costo dipende da tutto il progetto, non dalla selezione.
- **C-2:** durante Sposta la modifica si riapplica anche col mouse fermo.
  Ogni nuova revisione chiede un altro fotogramma: ciclo continuo, CPU
  sempre occupata, coda di presentazione piena.
- **C-3:** le operazioni che non modificano il modello (pan, rotellina,
  elastico, selezione a finestra) costano meno di 1 ms.
- **C-5 (corretta il 30/11/2026):** il contenuto del pannello costa
  0,05–0,14 ms; costa l'intestazione, che cresce con la selezione
  ([analisi-2-selezioni.md](analisi-2-selezioni.md), B-2).
- **C-6:** durante lo zoom l'atlante dei caratteri cresce fino a
  4096×4096 (circa 64 MB) ed è ricaricato per intero sulla GPU.
  Fotogrammi fino a 73 ms a 4K.

### Dal codice, da misurare sul PC dell'utente

- Presentazione con VSync e al massimo 1 fotogramma in coda
  (`LOW_LATENCY`, predefinito di eframe; corretto il 7/12 in P-6: prima
  qui c'era scritto "fino a 2").
- Vista 3D ridisegnata a ogni fotogramma (4K, multicampionamento 4×,
  ombre, cielo).
- Vertici 3D ricaricati per intero a ogni scena nuova.
- Il cursore di Windows è indipendente dalla geometria disegnata.

## Correzioni (errori del banco di prova)

1. **Selezione sbagliata nel primo banco.** Le linee venivano aggiunte alla
   selezione una alla volta con un'opzione che ogni volta la svuotava: in
   realtà si spostava **1 linea** in una pianta con N linee. I valori
   "Sposta 10 / 100 / 1.000 / 10.000 linee = 16 / 23 / 23 / 142 ms" sono
   quindi sbagliati. Misure corrette: [misure-grezze/3-selezione-contro-progetto.txt](misure-grezze/3-selezione-contro-progetto.txt).
   Da allora ogni banco **verifica la dimensione della selezione** prima di
   misurare.
2. **Variabile d'ambiente vuota.** In una prova isolata il codice
   diagnostico guardava solo se la variabile esisteva, e una variabile
   vuota bastava ad attivarlo. Così entrambe le serie confrontate usavano
   il calcolo ottimizzato. La misura di base è stata ripetuta senza la
   variabile (379 ms e 2.393 ms, coerenti con le misure precedenti).

## Ipotesi escluse con una prova

- **La verifica di selezione lineare (`Selection::contains`) non è la
  causa** del costo che cresce con la selezione. Con una ricerca a costo
  costante (solo copia isolata) i tempi sono rimasti uguali.
  **Corretto il 30/11/2026:** vale per 1.000 su 10.000, dove domina C-7;
  con selezioni più grandi pesa (95 ms con 10.000 selezionati). Vedi
  [analisi-2-selezioni.md](analisi-2-selezioni.md), B-3.
- **L'impronta del disegno calcolata a ogni fotogramma (`drawing_print`)
  è trascurabile:** 0,08 ms con 11.600 elementi disegnati.
- **La copia del modello per i lavori in sottofondo è piccola:** 0,5 ms per
  la casa, 2,5 ms con 10.000 linee.
- **La risoluzione 4K pesa poco sulla CPU:** Sposta 16–20 ms anche a 4K, e la
  triangolazione passa da 0,4 a 0,55 ms. Il costo per la GPU resta da
  misurare sul PC dell'utente.

## Prove hardware dell'utente

Monitor portato da 29,97 a 60 Hz e HDR spento: il ritardo resta. AutoCAD,
sulla stessa macchina, è fluido. La causa è nel software.

Macchina di riferimento:
- Windows 11 Pro, Intel Core i7-13620H, 32 GB;
- GPU integrata Intel UHD Graphics;
- monitor BenQ PD2700U, 3840×2160 via HDMI, 60 Hz, HDR spento;
- mouse verticale CSL / WD Plus GmbH 303887.

## Benchmark permanenti

`crates/creabim-app/src/bench_tests.rs` guida il vero riquadro della pianta
(`show_plan`) con eventi reali di puntatore, fotogramma per fotogramma.
Scenari:

- Sposta da 1 a 10.000 linee: in un progetto che contiene solo quelle
  (selezione = progetto) e in uno con 10.000 linee (conta il resto del
  progetto), con snap spenti e accesi;
- Sposta 160 e 640 linee in un progetto vuoto (come le prove dell'utente);
- Sposta 1, 100 e 1.000 polilinee di sei punti su 1.000;
- Sposta un muro e i muri del piano terra;
- BIM (`bench_move_bim_scenarios`): muri semplici (1 e tutti), muri
  multistrato (1 e tutti), muri con porte e finestre, un muro con
  giunzione (il vicino segue), solai e coperture, gruppo misto (muri,
  aperture, solai, pilastri, travi, tetti, scale, ringhiere, fondazioni,
  oggetti), rotazione del gruppo misto, progetto grande (casa più 24 copie
  del piano terra) con 1 muro e con tutto il piano spostati;
- Sposta col mouse fermo, poi una lunghezza digitata col mouse fermo
  (`bench_move_still_and_typed`): costo di ogni fotogramma senza input e
  quante volte cambia il modello, e la lunghezza digitata che deve
  spostare la selezione esattamente (linee, muri con porte e finestre,
  casa con 10.000 linee);
- Ruota, Scala, Copia (Duplica);
- trascinamento di un muro;
- elastico del muro e della polilinea;
- pan, zoom, selezione a finestra;
- costruzione della scena 3D (solo CPU).

Regole dei banchi:

- **Prima di misurare, ogni caso verifica di fare quello che dichiara:**
  comando attivo, fase di inseguimento, dimensione esatta della selezione,
  elementi effettivamente spostati, trascinamento in corso.
- **I casi di Sposta e Ruota verificano anche la correttezza**
  (`bench_edit`): durante il trascinamento ogni elemento selezionato che non
  dipende da un altro selezionato è cambiato, quelli ospitati (porte nei
  muri) conservano l'ospite, i muri collegati seguono, ogni riferimento
  trova il suo elemento, e la diagnostica vede la fase, OSNAP e la
  selezione; **Esc** riporta il progetto identico senza passi di
  annullamento; ripetuto e posato con un clic, aggiunge **un** passo,
  **Annulla** riporta il progetto identico e **Ripeti** quello posato.
- Una versione breve di tutti i casi gira a ogni `cargo test`
  (`benches_do_what_they_say`, `bim_benches_do_what_they_say_1..3`): un banco
  rotto, o un'operazione che non fa più quello che deve, se ne accorge la
  CI.
- **Esecuzione:** 3 fotogrammi di riscaldamento, poi 3 ripetizioni (meno
  fotogrammi per i casi lenti, circa 20 s al massimo per caso).
- **Tempi:** solo CPU (interfaccia, colonna di destra e triangolazione);
  GPU, presentazione e schermo non sono compresi. Per quelli c'è la
  diagnostica nell'app. Dal 1/12/2026 ogni riga dice anche le mediane di
  esclusione degli snap, ricerca degli snap, pianta ricostruita, modifica,
  vista 2D e colonna di destra (colonne in più nel CSV); la colonna di
  destra è disegnata accanto alla pianta come nell'app, per cui i totali
  non si confrontano con le misure precedenti senza sottrarla.
  Dal 2/12/2026 ogni fotogramma del banco fa anche il lavoro dei pannelli
  web (stati di barra in alto, colonna di sinistra, barra di stato,
  navigazione, confrontati con l'ultimo invio con la stessa funzione
  dell'app, `webui::Sent`): colonna `web_panels_ms`, compresa nel totale.
- **Nessuna soglia di tempo nella CI.** I tempi variano troppo da una
  macchina all'altra: i confronti si fanno prima e dopo, sulla stessa
  macchina.

```bash
# tutti i banchi, build ottimizzata, CSV in docs/prestazioni/misure/
bash docs/prestazioni/esegui-banchi.sh
# solo Sposta in 2D, a 4K con scala 150%
bash docs/prestazioni/esegui-banchi.sh bench_move_2d_lines 3840x2160x1.5
```

Misura di riferimento: [misure/20261128-base-6f6f94f-macchina-sviluppo.csv](misure/20261128-base-6f6f94f-macchina-sviluppo.csv).
È il codice di 6f6f94f con i banchi aggiunti, sulla macchina di sviluppo
(4 thread virtuali, senza GPU). Va confrontata solo con misure fatte sulla
stessa macchina.

## Diagnostica nell'app

Menu **Help › Performance diagnostics**. È spenta all'avvio. Si spegne
chiudendo il pannello. Procedura per l'utente: [collaudo.md](collaudo.md).
Codice: `crates/creabim-app/src/diag.rs` (misure e rapporto) e `diagui.rs`
(pannello, progetti di prova).

| Dato | Tipo |
|---|---|
| FPS e tempo tra fotogrammi durante l'interazione | misurato |
| Tempo CPU per fotogramma, dalla lettura dell'input alla consegna alla GPU (latenza interna) | misurato da eframe |
| Attesa dello schermo (VSync e coda) | stimato: intervallo meno CPU |
| Fasi del comando, per fotogramma: fuori comando, in attesa, avvio, trascinamento (mouse in movimento o fermo), conclusione; FPS reali di ogni fase | misurato |
| OSNAP, elementi selezionati, comando: per fotogramma | letto dall'app |
| Sezioni: modifica provvisoria, esclusione e ricerca degli snap, pianta ricostruita, scena 3D, vista 2D, colonna di destra, contenuto delle proprietà, menu e barre, colonna di sinistra | misurato (timer `Perf` già esistenti più tre nuovi) |
| Lavori in sottofondo avviati (disegni, scene 3D) | contati |
| Aggiornamenti del modello col mouse fermo | contati |
| Tempo GPU | non disponibile |
| Latenza fisica mouse → monitor | non misurabile dal programma |

Regole del riepilogo:
- **le pause non sono lentezza.** Quando nulla cambia, Volumen non
  ridisegna, ed è corretto. Un intervallo entra nelle statistiche solo se
  entrambi i fotogrammi fanno parte di un'interazione e se, tolto il lavoro
  del primo, sono passati meno di 250 ms. Così un fotogramma lento di 2 s
  conta, mentre una pausa di 2 s col mouse fermo no;
- **solo il thread dell'interfaccia.** Le sezioni misurate su altri thread
  (lavori in sottofondo, test in parallelo) non vengono attribuite al
  fotogramma.

**Rapporto.** *Record 30 s* registra 30 secondi. Alla fine il rapporto si
salva da solo, senza finestre di dialogo, in
`%APPDATA%\CreaBIM\diagnostics\Volumen-diagnostica-<data-ora UTC>-<commit>.txt`.
Contiene:
- versione e commit, sistema operativo, processore, scheda grafica, backend
  e driver;
- risoluzione e frequenza dello schermo (su Windows), finestra e scala;
- presentazione (dal codice), impostazioni grafiche;
- conteggio degli elementi per tipo, elementi selezionati, comando attivo;
- statistiche, sezioni e tutti i fotogrammi in CSV.

Non contiene nomi, testi né percorsi: lo verifica il test
`diag::tests::the_report_names_no_project_and_no_path`.

**Costo della diagnostica** (banchi `bench_diagnostics_*`, build
ottimizzata, macchina di sviluppo):
- spenta: 2–4 ns per sezione misurata, circa 0,01 µs per fotogramma;
- accesa: 37–40 ns per sezione, 0,25–0,29 µs per fotogramma;
- pannello aperto: riepilogo di 300 fotogrammi circa 0,04 ms (0,46 ms su
  3.600);
- Sposta, diagnostica spenta e accesa: differenze dentro il rumore della
  macchina virtuale (1 muro 19,9 / 20,9 ms; 1.000 linee su 10.000 551 / 475
  ms).

**Test che la proteggono:**
- `diag::tests::*`: statistiche, pause non contate, fotogrammi lenti
  contati, registrazione, spenta = niente raccolto, privacy del rapporto,
  date;
- `diagui::tests::*`: progetti di prova nella pianta giusta e selezioni
  esatte, pannello disegnato solo da accesa, voce del menu Help, rapporto
  salvato senza finestra di dialogo.

**Verificato nell'app vera** su Linux con Xvfb e renderer software
(lavapipe), build di debug: menu, pannello, progetto di prova, Sposta
1.000 linee registrato e rapporto salvato. **Non verificato** su Windows né
su una vera GPU: lo farà la prova dell'utente.

## Interventi proposti (nessuno ancora autorizzato)

O-10 (esclusione degli snap una volta sola), O-1 (niente lavoro col mouse
fermo), O-2 (coda a 1 fotogramma, come impostazione), O-3 e O-4 (anteprima
separata dal modello in pianta e in 3D), O-9 (3D non ridisegnato se nulla
cambia), O-8 (testo durante lo zoom), O-6 (pannello delle proprietà), O-5
(ricostruzioni parziali). Dettagli e rischi in [analisi.md](analisi.md).

Ogni intervento futuro richiede:
- misure prima e dopo, sulla stessa macchina e con le stesse impostazioni;
- test funzionali e di equivalenza;
- un commit separato;
- la verifica della CI e dell'anteprima.
