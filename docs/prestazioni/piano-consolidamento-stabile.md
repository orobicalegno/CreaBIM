# Piano di consolidamento della versione stabile (eseguito il 9/12)

Preparato il 7 dicembre 2026 su richiesta dell'utente.

**Eseguito il 9 dicembre 2026**, con l'autorizzazione esplicita dell'utente dopo il collaudo finale del motore (sette verifiche obbligatorie superate):
- **Volumen 1.0.0 stabile** pubblicata con il tag `stabile-volumen-1.0.0` su 9ee032f;
- il pacchetto è lo stesso file collaudato (`8b1814a0…b470c`);
- il tag è protetto dal ruleset 29105948.

Differenza dal §6: tag e release sono stati creati a mano dall'utente sul sito di GitHub, perché la sessione di Claude non poteva farlo. Esito e verifiche in [../stabile-1.0.0/README.md](../stabile-1.0.0/README.md).

Il testo qui sotto è il piano com'era prima dell'esecuzione.

## 1. Versione di riferimento

| Voce | Valore |
|---|---|
| Commit del codice | **9ee032f** (`9ee032fd779823cefda88c0b1d3d2692add6a527`), ramo `volumen-round2`, PR orobicalegno/CreaBIM#13 |
| Collaudi superati con questa versione | CG-1 (7/12, nove verifiche); tutte le fasi precedenti con le loro anteprime |
| Programma compilato dalla CI | commit di unione **21f0157** (9ee032f unito alla base `volumen-linux` 31de310): **stessi file** di 9ee032f (`git diff 9ee032f 21f0157` vuoto, verificato il 7/12). Il programma scrive 21f0157 in "Informazioni" e nei rapporti di diagnostica: è normale |
| Commit successivi | solo documenti (registrazione dei collaudi, questo piano, riepiloghi): nessuna riga di codice cambiata dopo 9ee032f |
| Anteprima permanente | `volumen-anteprima-20261207-1707-9ee032f` (pre-release, mai sostituita né cancellata) |

## 2. Pacchetti verificati

Dalla copia permanente `volumen-anteprima-20261207-1707-9ee032f`,
scaricata e controllata qui il 7/12:

| File | Dimensione | SHA-256 |
|---|---|---|
| `Volumen-windows-x64.zip` | 25.735.744 byte | `8b1814a024cc0e28cb4e85d731e05ffc5ee1ee5223cc68467a9490b46f9b470c` |
| dentro: `Volumen.exe` | 48.424.448 byte | `6184b938bfe8642d97ca0f83e9a973360c8dda490afd7b0912861fb505d98aa7` |
| dentro: `volumen-cli.exe` | 18.334.208 byte | `822dabb73520c7ec8e7bdfed1d0d8c50e252f926da8ee363c6bd02d9d931cee3` |
| `Volumen-linux-x64.tar.gz` | — | `93dc6d9d6bf6d8ef35c1ba76aa23648f29533651f1f779b25b11a21a60b7cef5` |
| `Volumen-1.1.2_20261207-x86_64.rpm` | — | `093ae09ad8428267b172bc0ee39f9da9ee04125a501e0e58d87cdacb153ed166` |

- L'impronta dello zip coincide con quella pubblicata in `SHA256SUMS.txt`.
  Fino al 7/12 sera coincideva anche con l'anteprima corrente
  `volumen-anteprima`; dal commit dei documenti 6b8b67d l'anteprima
  corrente è una **nuova compilazione** (stesso codice, file diversi):
  il riferimento è solo la copia permanente.
- I due eseguibili sono programmi Windows a 64 bit (PE32+) e contengono
  il commit 21f0157.
- **È il pacchetto che l'utente ha collaudato** per CG-1 (stesso commit,
  stessa compilazione). Il pacchetto stabile deve essere **questo stesso
  file**, non una nuova compilazione (vedi §7).

Sul PC, per controllare l'impronta (PowerShell):

```
Get-FileHash .\Volumen-windows-x64.zip -Algorithm SHA256
```

### Pacchetto Fedora (controllato qui l'8/12, non collaudato su Fedora)

Lo stesso giro della CI produce `Volumen-1.1.2_20261207-x86_64.rpm`
(26.832.972 byte, impronta nella tabella sopra, uguale a `SHA256SUMS.txt`).
Controlli fatti qui, senza installarlo (ambiente Ubuntu 24.04, non
Fedora):
- contenuto: `/usr/bin/volumen` (programma, contiene il commit 21f0157,
  la stessa compilazione dello zip), `/usr/bin/volumen-cli`, voce del
  menu delle applicazioni, icona, README e licenza (GPL-3.0-or-later);
  nessuno script di installazione;
- dipendenze dichiarate: glibc 2.35 o più recente, gtk3, webkit2gtk4.1,
  libsoup 3, libxkbcommon-x11 (presenti nelle Fedora recenti);
- `volumen-cli` del pacchetto sui cinque progetti d'esempio del 26/11:
  descrizione del modello, elenco delle viste, fogli A101, A201, A301,
  A601 e PDF **identici** a quelli del programma compilato qui; un file
  salvato dal pacchetto è uguale a uno salvato qui;
- `volumen` (l'interfaccia) avviato con uno schermo virtuale: si apre,
  mostra pianta, 3D, menu e pannelli della casa d'esempio, resta aperto
  senza errori del programma (solo 6 avvisi `Gdk-CRITICAL` della
  libreria grafica GTK: gli stessi 6 compaiono con il programma compilato
  qui, quindi non vengono dal pacchetto; non bloccano nulla). Immagine: [prove/finale/avvio-rpm-xvfb.png](prove/finale/avvio-rpm-xvfb.png).

**Prova dell'utente (8/12):** installato con `dnf` su Fedora, il
programma parte, ma i menu si aprono con zone nere: difetto **LX-1**
([../difetti-prioritari.md](../difetti-prioritari.md)), solo Linux, non
corretto. Finché LX-1 è aperto, il piano propone la stabile **solo per
Windows**; il pacchetto Fedora resterebbe un'anteprima.

Voce facoltativa 12 della checklist
([collaudo-finale-esito.md](collaudo-finale-esito.md), §11). Se, corretto
LX-1, l'utente vorrà la stabile anche per Fedora, servirà un nuovo
pacchetto collaudato (questo contiene il difetto).

Su Fedora, per controllare l'impronta e installare:

```
sha256sum Volumen-1.1.2_20261207-x86_64.rpm
sudo dnf install ./Volumen-1.1.2_20261207-x86_64.rpm
```

## 3. Risultati dei test (versione 9ee032f)

| Controllo | Dove | Esito |
|---|---|---|
| `cargo fmt --all --check` | qui e CI | superato |
| `cargo clippy --workspace --all-targets -- -D warnings` | qui e CI | superato |
| `cargo test --workspace` (senza fermarsi al primo errore) | qui, Linux | **superato**: 0 falliti; 518 test dell'applicazione, 165 della geometria, 309 del nucleo, più gli altri pacchetti |
| `cargo test --workspace` | CI, Linux e Windows | superato (run 47863931438) |
| Interfaccia web (`ui-tests`, menu a 5 scale × 2 schermi × 2 bordi) | qui | superato |
| Export IFC validato con IfcOpenShell, PDF, tabelle, formato JSON | CI | superato |
| Compilazione Windows e Linux | CI | superata |
| Test dello script di pubblicazione | CI | superato |

Dettagli e controlli in più del collaudo finale: [collaudo-finale-esito.md](collaudo-finale-esito.md).

## 4. Compatibilità dei progetti

- Progetti salvati dalle anteprime del **23/11** (bebf8e5) e del **26/11**
  (6f6f94f, prima della roadmap), nei formati `.creabim` e `.creabim.json`:
  si aprono con 9ee032f e contengono gli stessi dati (prova in
  [collaudo-finale-esito.md](collaudo-finale-esito.md), §5).
- Test automatici del salvataggio: andata e ritorno, Annulla e Ripeti
  conservati, file di una versione più nuova rifiutato con un messaggio
  chiaro, file danneggiati che danno errori e non chiusure improvvise.
- I **dati** salvati nel file non sono cambiati durante la roadmap:
  nessuna migrazione. È cambiato solo il modo di leggerli (gli indici
  interni, introdotti con P-1, non si salvano e si ricostruiscono
  all'apertura); la prova con i file vecchi qui sopra lo conferma.
- Anche il contrario funziona: la casa d'esempio salvata con 9ee032f si
  apre con l'anteprima del 26/11 con gli stessi dati, le stesse viste e
  gli stessi fogli (provato il 7/12). Un file scritto da una versione con
  un formato più nuovo viene rifiutato con un messaggio chiaro (test
  automatico).

## 5. Limiti noti

Elenco completo e classificato in
[collaudo-finale-esito.md](collaudo-finale-esito.md), §10. In breve:
- prestazioni: Offset, Specchia e copie con Ctrl di elementi BIM rifanno
  pianta e 3D interi; primo fotogramma di un comando lento nei progetti
  grandi; sezioni e prospetti aggiornati alla conferma;
- grafica: spigoli coperti solo in parte da un elemento uguale disegnati
  interi; cuciture interne visibili con le giunzioni accese;
- comandi: OS-1 (Specchia sul gruppo misto), OS-3 (Offset sulle linee);
- non verificati: DirectX 12, OpenGL, altre schede grafiche, latenza
  fisica.

## 6. Procedura proposta di pubblicazione (da approvare)

1. L'utente completa la checklist conclusiva
   ([collaudo-finale-esito.md](collaudo-finale-esito.md), §11) con
   l'anteprima `volumen-anteprima-20261207-1707-9ee032f`.
2. L'utente sceglie il nome della versione (proposta: **Volumen 1.0.0**;
   la versione interna dei pacchetti è oggi 1.1.2, ereditata da CreaBIM).
3. Con l'autorizzazione:
   - tag annotato **`stabile-volumen-1.0.0`** sul commit **9ee032f**
     (il nome non deve cominciare con la lettera "v": vedi §7);
   - release **non anteprima** con quel tag, con allegati **gli stessi
     file** della copia permanente (stesse impronte del §2) e
     `SHA256SUMS.txt`;
   - note della release: questo piano, i limiti noti e il collegamento al
     collaudo.
4. Verifica dopo la pubblicazione: scaricare lo zip dalla release
   stabile e controllare che l'impronta sia `8b1814a0…b470c`.
5. La copia permanente dell'anteprima resta com'è (doppio riferimento).

## 7. Osservazione sul flusso di rilascio (non corretta)

Il flusso `.github/workflows/release.yml` è quello originale di CreaBIM:
- parte con qualunque tag `v*`;
- **ricompila** il programma (quindi un eseguibile diverso da quello
  collaudato, anche se dallo stesso codice);
- chiama i file "CreaBIM" (`CreaBIM.exe`, `CreaBIM-<versione>-…zip`),
  non "Volumen";
- crea una release in bozza.

Il filtro `v*` vale per **qualunque** tag che comincia con la lettera
"v": anche `v1.0.0` e `volumen-v1.0.0` lo avvierebbero. Per
questo il piano propone un tag che comincia con un'altra lettera,
`stabile-volumen-1.0.0`, che non lo avvia, e la pubblicazione dei file
già collaudati. In alternativa, con l'approvazione dell'utente, si può
prima adattare `release.yml`. Adattare `release.yml` a Volumen è
una modifica alla CI: **non fatta**, da decidere con l'utente.

## 8. Tornare alla versione stabile in caso di regressioni future

**Per l'utente (PC):**
1. Scaricare lo zip della release stabile (o della copia permanente
   `volumen-anteprima-20261207-1707-9ee032f`).
2. Controllare l'impronta (`Get-FileHash`, §2).
3. Estrarlo in una cartella sua (per esempio `Volumen-stabile`) e avviare
   `Volumen.exe`. Le impostazioni e i progetti non si toccano.
4. I progetti salvati con versioni successive potrebbero non aprirsi
   nella stabile se usano novità: tenerne una copia salvata con la
   stabile prima di passare a una versione nuova.

**Nel repository (sviluppo):**
1. Il tag `stabile-volumen-1.0.0` resta fisso su 9ee032f: non si sposta e non si
   cancella.
2. Per confrontare un difetto nuovo con la stabile: scaricare la stabile
   e la versione nuova, ripetere il caso sulle due (come per le copie
   permanenti delle anteprime, CLAUDE.md).
3. Per correggere partendo dalla stabile: ramo nuovo dal tag
   (`git switch -c volumen-correzione-… stabile-volumen-1.0.0`), correzione con
   test, PR, anteprima, collaudo; poi una nuova versione (1.0.1). Nessun
   force push, nessun tag spostato.
4. Ogni fase della roadmap ha un interruttore nella diagnostica (B-1…B-5,
   P-6) che rimette il comportamento precedente: utile per capire se una
   regressione viene da una fase, senza cambiare versione.
