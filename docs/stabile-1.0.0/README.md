# Volumen 1.0.0 stabile

**Stato: pubblicata il 9 dicembre 2026**, dall'utente a mano sul sito di GitHub con la [guida-pubblicazione.md](guida-pubblicazione.md). Claude ha verificato la release dopo la pubblicazione, solo leggendo (§3).

**Scaricare:** https://github.com/orobicalegno/CreaBIM/releases/download/stabile-volumen-1.0.0/Volumen-windows-x64.zip
**Pagina della release:** https://github.com/orobicalegno/CreaBIM/releases/tag/stabile-volumen-1.0.0

| | |
|---|---|
| Commit di riferimento | `9ee032fd779823cefda88c0b1d3d2692add6a527` |
| Tag | `stabile-volumen-1.0.0` (leggero, protetto) |
| Release | "Volumen 1.0.0 (stabile)", id 475182343, non anteprima, segnata come "Latest" |
| Pacchetto | `Volumen-windows-x64.zip`, 25.735.744 byte, **lo stesso file** della copia permanente `volumen-anteprima-20261207-1707-9ee032f`, non ricompilato |
| SHA-256 zip | `8b1814a024cc0e28cb4e85d731e05ffc5ee1ee5223cc68467a9490b46f9b470c` |
| SHA-256 `Volumen.exe` | `6184b938bfe8642d97ca0f83e9a973360c8dda490afd7b0912861fb505d98aa7` |
| SHA-256 `volumen-cli.exe` | `822dabb73520c7ec8e7bdfed1d0d8c50e252f926da8ee363c6bd02d9d931cee3` |
| SHA-256 `SHA256SUMS.txt` allegato | `16aaa5d9ca6aa476b1fb254d50b5f094d8bb31b17fdb0c41dfb39378abc09d80` |
| Solo per | Windows 10/11, 64 bit. Linux non è parte della stabile: vedi LX-1 nel §5 |

File di questa cartella:
- [note-release.md](note-release.md): descrizione della release;
- [SHA256SUMS.txt](SHA256SUMS.txt): impronta dello zip;
- [guida-pubblicazione.md](guida-pubblicazione.md): i passi seguiti sul sito di GitHub.

## 1. Verifiche prima della pubblicazione (9/12, Claude)

- **Codice:**
  - nessuna modifica al programma dopo 9ee032f: `git diff 9ee032f` su `crates/` e `.github/` è vuoto;
  - i commit successivi toccano solo `docs/`.
- **DXF:**
  - nessun intervento iniziato né fatto;
  - il problema di scala dipendeva dalle unità del file di origine, in pollici invece che in millimetri (indicazione dell'utente, 9/12).
- **Pacchetto:**
  - lo zip, scaricato dalla copia permanente, ha dimensione e impronta uguali al suo `SHA256SUMS.txt`;
  - anche i due eseguibili estratti hanno le impronte attese.
- **Nome del tag:** libero. Non comincia con "v", quindi non avvia `release.yml`, che ricompilerebbe.
- **Release esistenti:** 59, tutte anteprime `volumen-anteprima…`. Elenco salvato con tag, id, stato e numero di file.
- **Automatismi:** `publish-preview.sh` crea e modifica solo `volumen-anteprima` e le sue copie datate; non tocca altre release.

## 2. Pubblicazione (9/12, utente)

L'utente ha seguito la guida. In questa sessione Claude non poteva creare tag né release: il collegamento a GitHub lo vieta.
- **Correzione in corso d'opera:** lo zip era stato caricato prima con il nome `Volumen-windows-x64.1.zip`; Claude l'ha notato e l'utente l'ha ricaricato con il nome giusto prima di pubblicare.
- **Verifica dell'utente:** impronta degli zip locali controllata, coincidente.
- **Ramo d'appoggio:** il tag è stato creato da GitHub sul ramo `base-stabile-1.0.0`, che parte da 9ee032f.

## 3. Verifiche dopo la pubblicazione (9/12, Claude, solo lettura)

| Verifica | Esito |
|---|---|
| Il tag `stabile-volumen-1.0.0` punta al commit | **`9ee032fd779823cefda88c0b1d3d2692add6a527`**: corretto |
| La release | pubblicata alle 13:01 UTC del 9/12, non bozza, non anteprima, "Latest", 2 file |
| Lo zip scaricato dal collegamento permanente | 25.735.744 byte, SHA-256 `8b1814a0…b470c`: **corretto**; `sha256sum -c SHA256SUMS.txt`: OK; uguale byte per byte allo zip collaudato (`cmp`) |
| Impronte calcolate da GitHub sui file caricati | zip `8b1814a0…b470c`, `SHA256SUMS.txt` `16aaa5d9…9d80`: concordano |
| Eseguibili contenuti | `Volumen.exe` `6184b938…8aa7`, `volumen-cli.exe` `822dabb7…cee3`: **corretti** |
| Protezione | ruleset 29105948 "Protezione versioni stabili Volumen": tipo tag, **attivo**, bersaglio `refs/tags/stabile-*`, nessuna eccezione (bypass vuoto), regole `deletion`, `update`, `non_fast_forward`. Nessuna regola sulle creazioni: le stabili future si possono creare |
| Anteprime precedenti | tutte le 59 release di prima ci sono ancora, con **stesso id, stesso stato e stesso numero di file**; nessuna sparita né cambiata |
| Release nuove | solo `stabile-volumen-1.0.0` e `volumen-anteprima-20261209-1300-f243978`. La seconda è la copia permanente creata dalla CI per il commit di sola documentazione f243978, come sempre: totale 61 |
| CI della PR dopo il commit f243978 | 7 controlli su 7 superati |

**Testo della release.** Quello pubblicato è il file [note-release.md](note-release.md) del commit f243978, con una frase finale leggermente diversa ("sarà protetto"). Dopo la pubblicazione, il file di questa cartella è stato precisato in due punti:
- l'elenco delle sette verifiche obbligatorie, che nel testo pubblicato era riassunto in modo impreciso: citava anche "prestazioni", che era la voce 8, raccomandata e non obbligatoria;
- la frase sulla protezione, ora attiva.

Aggiornare il testo pubblicato è a scelta dell'utente: non cambia né i file né le impronte.

**Ramo d'appoggio.** `base-stabile-1.0.0` esiste ancora e punta a 9ee032f. La guida dice che si può cancellare; il tag resta comunque.

**Cosa la protezione non copre.** Non sono attive le "release immutabili": l'interruttore vale per tutto il repository e bloccherebbe le anteprime, che sostituiscono i file della release `volumen-anteprima` e ne spostano il tag. Quindi un amministratore potrebbe, a mano, cancellare la release o sostituirne i file. Nessun automatismo lo fa:
- `publish-preview.sh` agisce solo sulle release `volumen-anteprima…`;
- `release.yml` parte solo con tag che cominciano con "v".

In caso di errore la release si ricrea identica: il tag è protetto, il file è nella copia permanente e le impronte sono qui.

## 4. Collaudi

**Automatici (7/12 su 9ee032f; dettagli in [../prestazioni/collaudo-finale-esito.md](../prestazioni/collaudo-finale-esito.md) §7–§8):**
- `cargo fmt --check` e `cargo clippy -D warnings`: superati;
- `cargo test --workspace`: **1.225 superati, 0 falliti**; 33 esclusi di proposito, perché sono i banchi delle prestazioni, lanciati a parte;
- banchi delle prestazioni rifatti su 9ee032f: prestazioni della roadmap confermate;
- menu web: 5 scale × 2 schermi × 2 bordi;
- CI completa su Linux e Windows (run 47863931438): IFC validato, PDF, formato JSON, script di pubblicazione;
- verifiche fatte qui:
  - Snap e clic;
  - salvataggio durante i comandi;
  - integrità del modello, Annulla, Ripeti ed Esc;
  - compatibilità con file del 23/11 e del 26/11;
  - coerenza tra pianta, sezioni, prospetti, 3D, fogli e PDF.

**Manuali, sul PC Windows dell'utente:**
- fasi collaudate con esito positivo, ciascuna con la sua anteprima permanente: B-1 (10 verifiche), B-S (6), B-2 (7), B-3 (7), B-4, B-5, P-6 (10), CG-1 (9) e menu;
- **collaudo finale del motore** (checklist del §11 di collaudo-finale-esito.md): **le sette verifiche obbligatorie superate** (comunicazione dell'utente, 9/12):
  1. DF-1, punto Snap al primo clic in un progetto BIM grande;
  2. DF-3, salvataggio e chiusura durante un comando non confermato;
  3. copia di recupero dopo chiusura forzata;
  4. progetti veri salvati con versioni precedenti;
  5. import DXF di un disegno vero;
  6. fogli e PDF;
  7. OS-1 senza danni al progetto;
- voci 8–12 (raccomandata e facoltative): l'utente non ne ha riferito l'esito, quindi sono considerate **non verificate**;
- pacchetto Fedora provato dall'utente l'8/12: menu con zone nere (LX-1); per questo la stabile è solo per Windows.

## 5. Limiti residui noti

Nessuno danneggia il progetto. Elenco completo e classificato in [../prestazioni/collaudo-finale-esito.md](../prestazioni/collaudo-finale-esito.md) §10.

- **Prestazioni:**
  - Offset, Specchia e copie con Ctrl di elementi BIM ricalcolano pianta e 3D interi a ogni movimento;
  - un gruppo misto di tutto il piano nel progetto da 24 copie impiega 2,7 s per fotogramma (misurato qui);
  - il primo fotogramma di un comando, nei progetti grandi, è lento;
  - sezioni, prospetti secondari e viste 3D software si aggiornano alla conferma;
  - durante un comando, la colonna delle proprietà mostra il fotogramma precedente;
  - White Model e Maquette con giunzioni spente rifanno la ricerca delle giunzioni (0,1 s nella casa, 1,2 s nel BIM 24).
- **Grafica (CG-1, limiti residui):**
  - uno spigolo coperto solo in parte da una faccia uguale si disegna intero;
  - possono restare brevi cuciture interne.
- **Comandi:**
  - OS-1: Specchia rifiuta il gruppo misto di un piano intero;
  - OS-3: Offset non accetta linee, polilinee e DXF.
- **Linux (LX-1):** sul pacchetto Fedora i menu si aprono con zone nere. Non corretto: in [../difetti-prioritari.md](../difetti-prioritari.md).
- **Versione interna:** il programma riporta ancora 1.1.2, ereditata da CreaBIM. "Informazioni" e i rapporti mostrano il commit 21f0157, cioè il commit di unione della CI, con gli stessi file di 9ee032f.
- **`release.yml`:** è ancora quello di CreaBIM: un tag `v*` ricompilerebbe e chiamerebbe i file "CreaBIM". Non toccato per scelta dell'utente.

## 6. Configurazioni grafiche non ancora verificate

Verificato solo sul PC Windows dell'utente, con la sua scheda grafica, la sua scala di Windows e il motore grafico scelto in automatico. Nell'ambiente di sviluppo il 3D gira su un renderer software, che non equivale a una scheda vera. **Non** verificati:
- DirectX 12 e OpenGL forzati (checklist voce 9);
- altre schede grafiche: integrate, altri produttori, driver vecchi;
- scale di Windows diverse da quella dell'utente, per esempio 100% e 200% (voce 10);
- monitor ad alta frequenza: 165 Hz solo in parte;
- portatile a batteria (voce 11);
- latenza fisica misurata con strumenti: le misure sono interne al programma;
- Linux, Fedora e Ubuntu: LX-1 noto;
- macOS: nessun pacchetto.

## 7. Ripristino della versione stabile in caso di regressioni future

**Sul PC dell'utente:**
1. Scaricare lo zip dal collegamento permanente qui sopra, oppure dalla copia identica `volumen-anteprima-20261207-1707-9ee032f`.
2. Controllare l'impronta in PowerShell: `Get-FileHash .\Volumen-windows-x64.zip` deve dare `8B1814A0…B470C`.
3. Estrarlo in una cartella separata, per esempio `Volumen-stabile`, e avviare `Volumen.exe`. Impostazioni e progetti non vengono toccati; si possono tenere più versioni affiancate.
4. Un progetto salvato con una versione più recente può non aprirsi nella stabile se usa novità. Prima di passare a una versione nuova, conservare una copia salvata con la stabile.

**Nel repository (sviluppo):**
1. Il tag `stabile-volumen-1.0.0` resta fisso su 9ee032f: è protetto dal ruleset 29105948 e non si sposta né si cancella.
2. Davanti a un difetto nuovo, scaricare la stabile e la versione nuova e ripetere il caso su entrambe: se c'è anche nella stabile, non è una regressione (CLAUDE.md).
3. Per correggere partendo dalla stabile:
   - ramo nuovo dal tag: `git switch -c volumen-correzione-… stabile-volumen-1.0.0`;
   - correzione con test, PR, anteprima, collaudo;
   - poi nuova stabile `stabile-volumen-1.0.1`, con la stessa procedura: stesso file dell'anteprima collaudata, impronte prima e dopo.
   Nessun force push, nessun tag spostato.
4. Gli interruttori della diagnostica (B-1…B-5, P-6) rimettono il comportamento precedente di ogni fase: servono a capire se una regressione viene da una fase, senza cambiare versione.
5. Se la release venisse cancellata o alterata per errore:
   - ricrearla sullo stesso tag;
   - ricaricare lo zip della copia permanente;
   - verificare le impronte di questa scheda.

## 8. Materiale conservato

Nessun test, banco o documento della roadmap è stato tolto o indebolito:
- **test antiregressione:** tutti nel codice di 9ee032f (1.225 test, tra cui quelli di DF-1…DF-5, B-1…B-5, P-6 e CG-1, con le prove inverse descritte nei documenti delle fasi);
- **banchi delle prestazioni:** i 33 banchi permanenti e `docs/prestazioni/esegui-banchi.sh` (i banchi di navigazione B-5 richiedono `BENCH_CARD=1`);
- **misure:** `docs/prestazioni/misure/`, `misure-grezze/`, riepilogo in `riepilogo-misure.md`;
- **rapporti, prove e video dell'utente:** `docs/prestazioni/rapporti-utente/`, `prove/`, `video/`;
- **documentazione delle fasi:** `docs/prestazioni/` (indice in `README.md`) e `docs/difetti-prioritari.md`;
- **anteprime permanenti:** tutte conservate (§3), compresa quella di riferimento.
