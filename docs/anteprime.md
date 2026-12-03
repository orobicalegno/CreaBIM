# Le anteprime di Volumen

Ogni pull request da un ramo `volumen-*` di questo repository pubblica le sue
build come pre-release **`volumen-anteprima`**, scaricabile senza account:

<https://github.com/orobicalegno/CreaBIM/releases/download/volumen-anteprima/Volumen-windows-x64.zip>

## Quando l'anteprima cambia

Solo quando **tutti** i controlli della CI sono passati sul commit:

- `test` su Linux e su Windows (formattazione, clippy, tutti i test, il test
  dello script di pubblicazione);
- `ifc` (export IFC validato con IfcOpenShell, PDF, schedule, formato JSON);
- `windows-build` e `linux-build`.

Se uno fallisce, il passo di pubblicazione non parte e resta l'ultima
anteprima valida. Lo stesso vale se fallisce la pubblicazione stessa.

## Le anteprime precedenti

Ogni anteprima pubblicata ha anche una **copia permanente**, che non viene mai
sostituita né cancellata: una pre-release chiamata

    volumen-anteprima-AAAAMMGG-HHMM-<commit>

(per esempio `volumen-anteprima-20261123-1915-eefdee0`), con gli stessi file.
Si trovano nella pagina *Releases* del repository. Servono a riprendere una
versione precedente, o a capire da quando c'è un problema scaricando la
versione di qualche giorno prima.

Per ora non vengono eliminate in automatico: una politica di conservazione
verrà decisa più avanti.

## Come viene sostituita (senza mai cancellarla)

Lo script è `.github/scripts/publish-preview.sh`:

1. se nel frattempo la PR ha un commit più nuovo, non pubblica nulla (lo farà
   la build più nuova);
1. fa la copia permanente: prima come bozza invisibile, poi controlla che
   ci siano tutti i file con la dimensione giusta, e solo allora la rende
   pubblica. Se qualcosa non va elimina quella bozza e si ferma: l'anteprima
   non viene toccata. Una nuova esecuzione per lo stesso commit riusa la
   copia già fatta;
2. rimette a posto ciò che un'esecuzione interrotta avesse lasciato a metà;
3. carica i file nuovi **accanto** ai vecchi, con il prefisso `next-`, e
   controlla che ci siano tutti e con la dimensione giusta: se no si ferma, e
   l'anteprima resta com'era;
4. solo allora scambia i file uno a uno (il vecchio diventa `prev-`, il nuovo
   prende il nome definitivo; `SHA256SUMS.txt` per ultimo), sposta l'etichetta
   `volumen-anteprima` sul commit e aggiorna le note;
5. infine elimina i file vecchi.

Due pubblicazioni non girano mai insieme (`concurrency: volumen-preview`,
senza interrompere quella in corso).

## Come è verificato

`.github/scripts/test-publish-preview.sh` prova lo script contro una
simulazione di GitHub (`.github/scripts/test/gh`), senza toccare le release
vere: prima pubblicazione, aggiornamento, caricamento interrotto, caricamento
corrotto, interruzione a metà dello scambio, build superata da un commit più
nuovo, copia permanente interrotta o corrotta; e controlla che la release non
venga mai cancellata e che ogni build pubblicata abbia la sua copia. Gira nella CI a
ogni build. È stato verificato anche che fallisce davvero se lo script perde
il controllo delle dimensioni o torna a ricreare la release.

## Anomalia del 2/12/2026: pubblicazione fallita con HTTP 404 (commit 9e6d328)

Nessuna modifica agli script o ai workflow è stata fatta per questa
anomalia: la sezione registra cosa è successo e cosa si ipotizza.

### Fatti verificati

- Run 46936429380, passo "Public preview download", commit `9e6d328`.
  Il passo è fallito tre volte, alle 18:31, 18:32 e 18:40 UTC (job
  143675735918, 143676698015, 143682057848; i due successivi rilanciati a
  mano col solo "re-run" del job).
- Ogni volta lo script `publish-preview.sh` è terminato 7-14 s dopo
  l'avvio con `gh: Not Found (HTTP 404)` ed exit code 1, senza scrivere
  nessuna riga di log propria. Non ha scritto "Kept as…", né "The
  permanent copy could not be made", né "Already kept".
- Le build e i test (Linux e Windows) di quel commit erano verdi. Gli
  artefatti scaricati erano completi, con l'impronta attesa.
- L'immagine del runner era la stessa (ubuntu-26.04, 20261122.9.1) della
  pubblicazione riuscita di `aff7e2c` alle 14:06.
- Durante e dopo i tre fallimenti, `volumen-anteprima` è rimasta
  intatta su `aff7e2c` (4 file). Nessuna release pubblica è stata
  toccata.
- Ogni tentativo fallito ha lasciato una release **in bozza** (non
  pubblica, senza tag git):
  - `volumen-anteprima-20261202-1831-9e6d328`;
  - `volumen-anteprima-20261202-1832-9e6d328`;
  - `volumen-anteprima-20261202-1840-9e6d328`.
  Ognuna ha tutti e 4 i file, alle dimensioni giuste. Lo script non le
  ha eliminate.
- Interrogando l'elenco delle release dalla sessione di sviluppo
  (accesso di amministratore), le tre bozze **non comparivano** tra le
  18:33 e le 18:41 UTC. Comparivano alle 20:03.
- Il quarto tentativo, rilanciato alle 20:02 (job 143740483366), è
  riuscito. Ha creato la copia permanente
  `volumen-anteprima-20261202-2002-9e6d328` e spostato
  `volumen-anteprima` su `9e6d328`.
- Verifica delle tre bozze (3/12/2026):
  - RPM e tar.gz sono identici alla copia permanente (stessa impronta
    SHA-256);
  - gli zip per Windows hanno impronte diverse, perché ogni tentativo
    ricomprime;
  - il contenuto degli zip è identico byte per byte: `Volumen.exe`
    `9e163dba…`, `volumen-cli.exe` `d5b42b26…`.
  Nessuna bozza contiene quindi artefatti unici.
- L'eliminazione delle bozze, autorizzata dall'utente il 3/12/2026, non
  è riuscita dalla sessione di sviluppo: GitHub ha risposto "Creating,
  editing, or deleting releases is not permitted for this session type"
  (HTTP 403). Le bozze vanno eliminate a mano dalla pagina Releases.

### Dove si ferma lo script (dalla lettura del codice, non da un log)

Nel passo 1b:
1. `gh release create … --draft` crea la bozza;
2. `release_of "$keep_tag"` ne cerca l'id nell'elenco delle release;
3. `assets_of "$kid"` legge i file della bozza.

Se l'id risulta vuoto, l'indirizzo diventa `releases//assets`, che
risponde 404. Con `set -euo pipefail` il fallimento dentro
`got=$(assets_of … | awk …)` chiude lo script prima di qualsiasi
messaggio, e la pulizia della bozza (che esiste solo nei rami `|| { … }`
della creazione e del controllo) non viene raggiunta. Questo spiega
insieme le tre cose osservate:
- il 404 senza righe di log;
- la bozza lasciata con tutti i file;
- l'anteprima non toccata.

### Ipotesi (non verificate)

1. **Ritardo dell'elenco delle release (la più probabile).** Subito dopo
   la creazione, la bozza non compare ancora nell'elenco
   (`GET /releases`), anche se esiste. A favore:
   - dalla sessione di sviluppo le bozze non si vedevano per decine di
     minuti, poi sì;
   - lo stesso script, con lo stesso token, più tardi è riuscito.
   Non verificato: il comando esatto che ha risposto 404, perché lo
   script non lo scrive.
2. **Un'interruzione temporanea di GitHub.** È compatibile con tutto, ma
   non spiega perché le bozze fossero invisibili anche dopo.
3. **Paginazione.** Prima di questi tentativi le release erano
   esattamente 30, cioè una pagina. Con la prima bozza diventavano 31.
   È poco probabile, perché la bozza nuova è la più recente e sta nella
   prima pagina; resta da escludere con una prova.

### Possibili correzioni (da autorizzare, non applicate)

- Prendere l'id della bozza dalla risposta della creazione, invece di
  cercarla nell'elenco. Oppure ripetere la ricerca per qualche secondo
  prima di arrendersi.
- Con un id vuoto, fermarsi con un messaggio chiaro, senza chiamare
  `releases//assets`.
- Eliminare la bozza in ogni caso di errore dopo la creazione, con un
  `trap`.
- Scrivere nel log ogni passo, così il prossimo errore dice dove è
  successo.
- Aggiungere a `test-publish-preview.sh` un caso con l'elenco in
  ritardo, e verificare che fallisca con lo script di oggi.
