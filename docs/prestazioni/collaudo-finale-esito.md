# Collaudo finale del motore: esito delle verifiche fatte qui

Autorizzato dall'utente il 7 dicembre 2026, dopo il collaudo positivo di
CG-1, secondo il piano [collaudo-finale-motore.md](collaudo-finale-motore.md).
Versione di riferimento: **9ee032f** (anteprima permanente
`volumen-anteprima-20261207-1707-9ee032f`), già collaudata dall'utente.

**Che cosa è stato fatto:** solo verifiche. **Nessuna modifica al
codice**, nessuna nuova ottimizzazione, nessun nuovo difetto corretto.
Le misure già documentate non sono state ripetute: c'è solo un controllo
finale dei banchi permanenti (§8). Test e banchi sono stati eseguiti sul
ramo attuale (commit b557d63), il cui codice è identico a 9ee032f: dopo
ci sono solo documenti (`git diff --stat 9ee032f -- crates` vuoto).

**Dove:** ambiente di sviluppo (Linux, 4 processori virtuali, nessuna
scheda grafica vera: il 3D gira su un renderer software). Ciò che qui non
si può provare è elencato nel §9 e raccolto nella checklist per il PC
(§11).

## 1. Riepilogo

| Area richiesta | Esito qui | Resta da provare sul PC |
|---|---|---|
| DF-1: Snap e clic | **superato** (test automatici) | sì, breve: clic rapidi nel progetto grande |
| DF-3: salvataggio, chiusura e recupero durante un comando | **superato** (test automatici) | sì, breve: chiusura durante Sposta e riapertura |
| Integrità del modello e relazioni BIM | **superato** | no |
| Annulla, Ripeti, Esc, conferma | **superato** | no (già collaudati in B-1…P-6) |
| Salvataggio, riapertura, progetti esistenti | **superato**, anche con file delle versioni del 23/11 e del 26/11 | sì: un progetto vero dell'utente |
| Coerenza tra pianta, sezioni, prospetti, 3D e fogli | **superato** | no |
| Qualità della rappresentazione grafica | **superato** nel renderer software | solo con altre configurazioni grafiche |
| Conservazione delle prestazioni | **superato** | consigliato: un rapporto di diagnostica sul progetto grande |
| Nessuna regressione nelle funzioni già collaudate | **superato** (test, ui-tests) | no |

**Nessun difetto nuovo trovato.** Nessun difetto bloccante noto aperto.

## 2. DF-1: precisione e immediatezza di Snap e clic

Correzione del 5/12 (punto preso alla pressione del tasto). Test che la
fissano, tutti superati su 9ee032f:
- `move_takes_each_point_as_the_button_goes_down`: Sposta prende il
  punto base e quello d'arrivo alla pressione, con lo Snap mostrato,
  anche nei casi che nel banco di B-0 facevano perdere il clic (mano che
  si muove a tasto premuto, fotogrammi così lenti che il clic dura più di
  quanto egui accetta); ogni punto preso è il marcatore;
- `a_press_as_the_move_starts_is_its_base_point`,
  `the_press_that_places_a_move_selects_nothing_after`: nessun clic perso
  o "consumato" all'inizio e alla fine di un comando;
- `a_3d_command_click_is_where_the_button_went_down_however_slow`: nella
  vista 3D, anche con fotogrammi lentissimi;
- `while_following_the_snaps_are_those_of_what_is_shown` (B-S) e
  `df4_no_snap_is_left_where_the_walls_that_follow_were` (DF-4): gli Snap
  offerti sono quelli di ciò che si vede;
- `the_diagnostics_list_each_click_with_the_snap_shown`: il rapporto di
  diagnostica registra ogni clic con lo Snap mostrato.

Già collaudato dall'utente: P-6 punto 4 ("fermarsi su un punto Snap e
cliccare subito: il punto preso è quello del marcatore", superato il
7/12); rapporto formato 6 del 5/12 (4 clic su 4 presi al primo colpo).
**Manca** solo la prova nelle condizioni in cui il difetto era comparso:
progetto grande, molti clic rapidi (§11, voce 1).

## 3. DF-3: salvataggio, chiusura e recupero con operazioni non confermate

Test superati su 9ee032f:
- `save_during_a_command_writes_nothing_and_says_so`: Ctrl+S durante un
  comando non scrive la posizione provvisoria e lo dice;
- `the_recovery_copy_and_the_close_save_hold_only_what_was_confirmed`:
  la copia di recupero e il salvataggio alla chiusura contengono solo ciò
  che è confermato;
- `the_autosave_holds_only_what_was_confirmed` (DF-2);
- `v10_closing_or_opening_a_project_during_a_move_ends_the_move`: aprire
  o chiudere un progetto durante Sposta chiude il comando senza portarlo
  nel progetto.

Il salvataggio scrive sempre lo stato confermato del documento
(`doc.confirmed()`): durante un comando l'anteprima non è nel documento
(B-1), quindi non può finire nel file.

Già collaudato dall'utente: B-1, "Salva durante un comando: rifiutato
con il messaggio" (5/12). **Manca** la chiusura del programma durante un
comando e la riapertura (§11, voci 2 e 3).

## 4. Integrità del modello, relazioni BIM, Annulla, Ripeti, Esc

Test automatici superati su 9ee032f (elenco completo con `cargo test
--workspace`, §7):
- **relazioni BIM:** indice dei riferimenti inversi (P-1) sempre uguale a
  quello ricostruito da zero dopo ogni modifica; giunzioni muro–solaio–
  tetto; aperture nei muri; stanze; ricostruzione locale della pianta
  (B-2, B-3) e del 3D (B-4) **uguale bit per bit** alla ricostruzione
  intera, dopo ogni passo, conferma, Annulla, Ripeti ed Esc;
- **Annulla e Ripeti:** 48 test (`undo_tests`), tra cui finestre con
  Salva/Annulla (Annulla toglie solo il lavoro della finestra), catene di
  comandi, Esc dopo Ctrl+Z durante Sposta, duplicati annullati;
- **ripetizione dei comandi:** Invio e clic destro breve non ripetono mai
  Annulla e Ripeti;
- **conferma:** il modello cambia una volta sola, alla conferma; un
  comando annullato con Esc lascia il progetto com'era.

## 5. Salvataggio, riapertura e compatibilità dei progetti

**File delle versioni precedenti** (scaricati dalle copie permanenti del
23/11, bebf8e5, e del 26/11, 6f6f94f, cioè prima della roadmap): la casa
d'esempio nei formati `.creabim` e `.creabim.json`, e le varianti
multistrato, con tipi, arredata, con giardino, salvate dal programma di
quei giorni. Aperte con 9ee032f:
- descrizione completa del modello (`export-json`): **identica** a
  quella della versione che le ha salvate, per tutti i 12 file;
- elenco delle viste: identico.

**Al contrario:** la casa d'esempio salvata con 9ee032f si apre con la
versione del 26/11 con gli stessi dati, viste e fogli.

**Test automatici** (`crates/creabim-store/tests/store.rs` e simili):
andata e ritorno, Annulla e Ripeti conservati, file di una versione più
nuova rifiutato con un messaggio chiaro, file danneggiati che danno un
errore e non una chiusura improvvisa.

I dati salvati non sono cambiati durante la roadmap; è cambiato solo il
modo di leggerli (gli indici interni si ricostruiscono all'apertura).

## 6. Coerenza tra pianta, sezioni, prospetti, viste 3D e fogli; qualità grafica

Confronto fra la versione del 26/11 (prima della roadmap) e 9ee032f,
sugli stessi file, con il renderer software (lo stesso che produce viste
3D salvate, fogli e PDF):
- **65 viste** (piante, sezioni, prospetti, viste 3D) di cinque progetti
  d'esempio: 63 con le **stesse linee**; 2 sezioni (A-A e B-B della casa)
  con le stesse linee ma qualche tratto scritto nel verso opposto o in un
  altro ordine (un sottile strato di 0,25 mm sulla carta: stesso
  rettangolo, stessi spessori). Nessuna differenza visibile;
- **29 fogli**: 28 identici, 1 (A201, sezioni) con la stessa differenza
  di solo ordine;
- **5 PDF**: stesse istruzioni di disegno, in ordine diverso (stessa
  dimensione in byte).

I progetti d'esempio usano lo stile Shaded: le sole differenze attese,
quelle di CG-1 in White Model e Maquette (linee di giunzione tolte),
sono già documentate e collaudate ([cg1-risultati.md](cg1-risultati.md)).

La coerenza tra pianta, 3D e modello durante i comandi è fissata dai test
di equivalenza di B-2…B-5 e P-6 (§4). La qualità della pianta durante
zoom e pan (DF-5) è fissata da un test: ogni fotogramma in movimento è
identico a quello a vista ferma.

Non provato qui: l'aspetto sulla scheda grafica vera (§9).

## 7. Test automatici (versione 9ee032f)

| Controllo | Esito |
|---|---|
| `cargo fmt --all --check` | superato |
| `cargo clippy --workspace --all-targets -- -D warnings` | superato |
| `cargo test --workspace` (senza fermarsi al primo errore) | **superato**: 1.225 test, 0 falliti (518 dell'applicazione, 309 del nucleo, 165 della geometria, più gli altri pacchetti); 33 esclusi di proposito: sono i banchi delle prestazioni, lanciati a parte (§8) |
| interfaccia web (`ui-tests`: menu a 5 scale × 2 schermi × 2 bordi) | superato |
| CI della PR su 9ee032f (Linux e Windows, IFC validato, PDF, formato JSON, script di pubblicazione) | superata (run 47863931438) |

## 8. Conservazione delle prestazioni

Banchi permanenti rifatti una volta su 9ee032f (codice identico al
commit dei documenti b557d63), schermo simulato 3840 × 2160 al 150%,
profilo `fast`: [misure/20261207-2001-b557d63-vm.csv](misure/20261207-2001-b557d63-vm.csv).
Il rumore di questa macchina è del 15–30% fra un giro e l'altro.
Esito: **29 banchi su 29 superati** (ogni banco controlla anche che il
risultato sia giusto), in 1 h 51 min.

**Rispetto alla misura completa precedente** (3/12, fine di P-3 e W,
[misure/finale-6a9ada7.csv](misure/finale-6a9ada7.csv), stesse
condizioni): tutti i 51 casi in comune sono uguali o più rapidi; nessuno
peggiora oltre il rumore. Alcuni esempi (mediana per fotogramma):

| Caso | 3/12 | 7/12 |
|---|---|---|
| Sposta 1.000 linee su 10.000 | 162 ms | 36 ms |
| Sposta 10.000 linee su 10.000 | 212 ms | 124 ms |
| Sposta 1 muro (casa) | 26,8 ms | 16,5 ms |
| Muri con porte e finestre | 28,7 ms | 15,0 ms |
| Progetto grande (24 copie): 1 muro | 11.536 ms | 233 ms |
| Progetto grande (24 copie): gruppo misto di tutto il piano | 10.451 ms | 2.678 ms |
| Scena 3D costruita dal modello | 56,0 ms | 18,0 ms |
| Disegna una polilinea; zoom con la rotellina | 2,1; 1,2 ms | 2,2; 1,2 ms (uguali) |

**Rispetto alle fasi successive** (valori dei documenti di fase):

| Caso | Valore della fase | 7/12 |
|---|---|---|
| BIM 24, Sposta 1 muro (B-3, B-5) | 215–244 ms; 212 ms | 203 ms |
| BIM 8, Sposta 1 muro (B-3) | 98–108 ms | 64 ms |
| BIM 24, Sposta 1 linea (B-2) | 144 ms | 110 ms |
| Sposta 1 linea su 10.000 (B-2) | 49 ms | 31 ms |
| Specchia / Offset 1 muro, casa, con il 3D (B-S) | 24–28 ms | 21 / 23 ms |
| P-6: fotogrammi con la pianta un passo indietro (casa, BIM 8, BIM 24; 60 e 165 Hz) | 0 su 40 | **0 su 40** in tutti i casi (con P-6 spento 32–38) |
| P-6: 3D allineato a mouse fermo, BIM 8 | 187–460 ms | 139–167 ms |
| P-6: 3D allineato a mouse fermo, BIM 24 | 374–437 ms | 210–281 ms |
| Indice dei riferimenti costruito da zero (casa + 10.000 linee; BIM 24) | — | 0,6; 0,3 ms |

**Zoom e pan (B-5)**, rifatti nelle condizioni di B-5 (finestra 1600 ×
1000, scheda grafica simulata con `BENCH_CARD=1`): la misura completa
sopra disegna la pianta senza scheda, come prima di B-5, quindi per
questi casi non vale. Mediana per fotogramma:

| Caso | B-5 (6/12) | 7/12 (quattro giri) |
|---|---|---|
| BIM 8: zoom rapido | 1,31 ms | 1,32 ms |
| BIM 8: fine del movimento | 8,5 ms | 8,7 ms |
| CAD 10.000 linee: zoom rapido | 2,00 ms | 1,80 ms |
| BIM 24: zoom rapido | 3,01 ms (2,2–3,3 nei turni) | 2,5–4,4 ms |
| BIM 24: pan rapido | 2,04 ms | 2,2–3,1 ms |
| BIM 24: fine del movimento | 22,3 ms | 20,9–28,6 ms |

I valori di BIM 24 variano da un giro all'altro quanto nei turni di B-5:
nessuna perdita oltre il rumore. Il p95 resta basso (2,8–5,4 ms per lo
zoom rapido, contro 38 ms prima di B-5): niente scatti.

Dati: [misure/20261207-2001-b557d63-vm.csv](misure/20261207-2001-b557d63-vm.csv)
(misura completa), [misure/20261207-2200-b557d63-vm.csv](misure/20261207-2200-b557d63-vm.csv)
(B-5 con la scheda simulata), [misure/20261207-2159-b557d63-vm.csv](misure/20261207-2159-b557d63-vm.csv)
(B-5 senza scheda, per confronto). La ricerca delle giunzioni (CG-1) è
stata misurata oggi stesso in [cg1-risultati.md](cg1-risultati.md) e non
è stata ripetuta.

**Conclusione:** le prestazioni raggiunte sono conservate. Nessuna
misura dice che 9ee032f sia più lenta delle versioni collaudate.

Nota per le misure future: i banchi di zoom e pan di B-5 vanno lanciati
con `BENCH_CARD=1`; lo script `esegui-banchi.sh` non lo imposta (il
documento di B-5 lo dice solo nei dati grezzi). Solo annotato, script
non cambiato.

## 9. Verifiche non eseguibili qui

- Scheda grafica vera (qui solo renderer software): aspetto e tempi del
  3D e della pianta disegnata dalla scheda.
- DirectX 12 e OpenGL (punto 11 di P-6, mai riportato).
- Scala di Windows diversa da quella dell'utente (100%, 125%, 200%).
- WebView2 vero (i menu sono provati qui con Chromium).
- Latenza fisica (dal mouse allo schermo), schermo a 165 Hz, mouse vero.
- Progetti reali dell'utente.
- Altre schede grafiche (oltre all'Intel UHD dell'utente).

## 10. Criticità residue, classificate

### 10.1 Difetti bloccanti per la versione stabile
- **Nessuno aperto.**
- DF-1 e DF-3 sono corretti e provati dai test e in parte dall'utente;
  diventerebbero bloccanti solo se la checklist (§11, voci 1–3) li
  facesse ricomparire.

### 10.2 Difetti non bloccanti (nessun danno al progetto)
- **CG-1, limiti residui:** uno spigolo coperto solo in parte da una
  faccia uguale di un altro elemento si disegna intero (nella casa
  d'esempio solo in punti non visibili); con le giunzioni accese, e negli
  altri stili, le cuciture interne di una faccia divisa in pezzi possono
  restare come linee corte.

- **LX-1 (8/12, solo Linux):** sul pacchetto Fedora i menu si aprono con
  zone nere (trasparenza della finestrella dei menu non supportata su
  Linux, codice del 12/11, prima della roadmap). Non riguarda Windows;
  sarebbe bloccante per una stabile anche Fedora. Non corretto, in attesa
  di decisione ([../difetti-prioritari.md](../difetti-prioritari.md), LX-1).

### 10.3 Limiti prestazionali noti (funzionano, più lenti)
- Offset e Specchia di muri, copie con Ctrl di elementi BIM: pianta e 3D
  interi a ogni movimento (casa: circa 20 ms qui; nei progetti grandi
  molto di più).
- Gruppo misto di tutto il piano nel progetto da 24 copie: 2,7 s per
  fotogramma qui.
- Primo fotogramma di un comando nei progetti grandi (prepara il fondo).
- Sezioni, prospetti secondari e viste 3D software aggiornati alla
  conferma, non durante il movimento.
- Colonna delle proprietà: durante un comando mostra i valori del
  fotogramma precedente.
- Vista 3D rifatta intera in White Model e Maquette con le giunzioni
  spente: circa 0,1 s (casa) e 1,2 s (BIM 24) per la ricerca delle
  giunzioni.

### 10.4 Problemi da affrontare perfezionando i singoli comandi
- **OS-1:** Specchia rifiuta il gruppo misto del piano terra della casa
  d'esempio ("references missing element"); il progetto non si danneggia.
- **OS-3:** Offset non accetta linee, polilinee e disegni DXF.
- Offset, Specchia e copie con Ctrl di elementi BIM senza anteprima
  locale (il limite del §10.3).

### 10.5 Verifiche non eseguibili in questo ambiente
Quelle del §9, raccolte nella checklist del §11.

## 11. Checklist conclusiva per il PC dell'utente

**Esito (9/12/2026, comunicato dall'utente):**
- **voci 1–7, obbligatorie: tutte superate**;
- voce 5 (DXF): un primo problema di scala dipendeva dalle unità del file di origine (pollici invece di millimetri); corrette le unità, l'import è corretto, quindi nessuna modifica al codice;
- voci 8–12: esito non riferito, quindi considerate non verificate;
- la voce 12 (Fedora) era già stata provata l'8/12: LX-1.

Seguito: Volumen 1.0.0 stabile, [../stabile-1.0.0/README.md](../stabile-1.0.0/README.md).

Con l'anteprima permanente `volumen-anteprima-20261207-1707-9ee032f`
(quella già usata per CG-1). **Non** serve ripetere ciò che è già stato
collaudato (B-1, B-S, B-2, B-3, B-4, B-5, P-6, CG-1, menu). Sono undici
voci brevi; le ultime quattro sono facoltative.

1. **DF-1.** Progetto BIM grande (Diagnostica → progetti di prova, BIM
   8), Sposta di un muro: venti clic rapidi su punti Snap (punto base e
   arrivo), anche appena dopo aver mosso il mouse. Ogni clic deve
   prendere il punto mostrato al primo colpo. Alla fine, rapporto di
   diagnostica (formato 6).
2. **DF-3.** Casa d'esempio salvata con un nome. Avviare Sposta su un
   muro, muovere il mouse **senza** confermare e chiudere il programma
   dalla X della finestra (accettando il salvataggio se chiesto).
   Riaprire: il muro è al suo posto di prima, senza la posizione
   provvisoria. Lo stesso aprendo un altro progetto durante Sposta.
3. **Copia di recupero.** Con Sposta in corso, chiudere il programma
   dal Task Manager (chiusura forzata), riaprire: se viene offerta la
   copia di recupero, deve contenere solo il lavoro confermato.
4. **Progetti dell'utente.** Aprire due progetti veri salvati con
   versioni precedenti (prima del 28/11 e durante la roadmap): si aprono,
   piante, sezioni, 3D e fogli come prima; salvare con un nuovo nome e
   riaprire.
5. **Import DXF** di un disegno vero: compare nella pianta giusta,
   visibile; Sposta e zoom fluidi.
6. **Fogli e PDF** di un progetto vero: esportare un PDF e confrontarlo
   a occhio con uno fatto con una versione precedente.
7. **OS-1** (solo verifica che non danneggi): Specchia sul gruppo misto
   del piano terra della casa d'esempio; dopo il rifiuto, il progetto si
   salva e si riapre uguale.
8. **Prestazioni (rapporto).** Progetto grande con 10.000 elementi
   selezionati, Sposta per qualche secondo e rapporto di diagnostica:
   è il confronto mancante dopo il 2/12 (riepilogo delle misure, §2).
9. (Facoltativo) **DirectX 12 e OpenGL:** avvio con `set
   WGPU_BACKEND=dx12` e poi `opengl` in un file `.bat`; casa d'esempio,
   zoom, Sposta, orbita 3D, stili Shaded, White Model e Maquette; il
   rapporto conferma la configurazione.
10. (Facoltativo) **Scala di Windows** 100% e 200% (oltre a quella
    usata): testi, maniglie e Snap allineati al cursore; menu leggibili.
11. (Facoltativo) **Portatile senza alimentatore:** fluidità di Sposta e
    zoom nel progetto grande.
12. (Facoltativo, solo se la stabile deve uscire anche per Fedora)
    **Pacchetto Fedora** della stessa copia permanente: controllare
    l'impronta (`sha256sum`, deve essere `093ae09a…d153ed166`),
    installarlo con `sudo dnf install ./Volumen-1.1.2_20261207-x86_64.rpm`,
    avviare Volumen dal menu delle applicazioni, aprire la casa
    d'esempio: pianta, 3D, menu, Sposta di un muro, salvataggio e
    riapertura. Qui il pacchetto è stato aperto e provato senza
    installarlo ([piano-consolidamento-stabile.md](piano-consolidamento-stabile.md), §2).

Se una voce non va, annotare progetto, vista, comando, stile e
configurazione grafica, con un rapporto di diagnostica. Le voci 1–7
decidono la versione stabile; la 8 è consigliata (conferma le
prestazioni con un numero); 9–12 servono a completare i limiti noti.
