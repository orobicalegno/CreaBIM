# P-7 fase A (A1 e A2): risultati (dicembre 2026, conclusa)

Sono stati autorizzati solo A1 e A2, secondo il [piano](p7-piano.md). A3,
A4 e la fase B non sono stati toccati.

## Condizioni di misura

- Profilo `fast`, un banco alla volta (`--test-threads=1`), stessa
  macchina, prima e dopo uno di seguito all'altro.
- Sono tempi di CPU su Linux senza GPU vera. Sul PC dell'utente i valori
  assoluti sono diversi; contano i rapporti.
- "Prima" vuol dire 5dc7600 (l'ultima anteprima prima di P-7) con il solo
  banco nuovo aggiunto.

Dati grezzi:
- [misure-grezze/prima-p7a-5dc7600.txt](misure-grezze/prima-p7a-5dc7600.txt);
- [misure-grezze/dopo-p7a-bce2478.txt](misure-grezze/dopo-p7a-bce2478.txt)
  e [la ripetizione](misure-grezze/dopo-p7a-bce2478-ripetizione.txt);
- [misure-grezze/p7a-pianta-e-tempi.txt](misure-grezze/p7a-pianta-e-tempi.txt).

## Banco nuovo: la pianta costruita da zero (commit 97d61c1)

`bench_plan_build` costruisce la pianta del piano terra a ogni nuova
revisione. Lo fa su progetti BIM di 1, 4, 8 e 16 copie e sulla casa con 0,
5.000 e 10.000 linee, e stampa un'impronta del disegno. Un'ottimizzazione
deve lasciare ogni impronta uguale.

**Fatto scoperto (preesistente, non corretto).** Due costruzioni della
stessa pianta possono dare il contorno di un locale che comincia da un
angolo diverso. È lo stesso poligono, con gli stessi punti bit per bit,
solo ruotato: la ricerca del locale tra i muri percorre un insieme "hash"
senza ordine fisso. Nel disegno non si vede. Il banco confronta quindi una
forma canonica, in cui ogni contorno parte dal suo angolo più basso e gli
identificativi sono sostituiti dal loro posto nel modello. Tutte le
coordinate restano confrontate esattamente.

## Conferma e costo, prima di intervenire

Le inefficienze sono state misurate con una sonda provvisoria (contatori,
mai salvata nel codice):

| Pianta | Tempo totale | Contorni dei controsoffitti (A1) | Letture dello Standard (A2) |
|---|---|---|---|
| BIM 1 copia | 43 ms | 70 calcoli, 16 ms | 59, 0,2 ms |
| BIM 4 copie | 266 ms | 178 calcoli, 124 ms | 59, 0,3 ms |
| BIM 8 copie | 835 ms | 322 calcoli, 437 ms | 59, 0,4 ms |
| BIM 16 copie | 3.116 ms | 610 calcoli, 1.826 ms | 59, 0,5 ms |
| casa + 0 linee | 15 ms | 34 calcoli, 3,7 ms | 59, 0,2 ms |
| casa + 5.000 linee | 49 ms | 34 calcoli, 3,8 ms | 5.059, 10,7 ms |
| casa + 10.000 linee | 111 ms | 34 calcoli, 4,2 ms | 10.059, 21,3 ms |

I controsoffitti sono sempre 9: il contorno dello stesso locale veniva
ricalcolato decine di volte, una per ogni oggetto appeso e per ogni punto
cercato.

## A1: contorno del locale di un controsoffitto, una volta per revisione (commit 6e5136b)

Il contorno è tenuto per revisione del modello e per locale, per le
ultime 4 revisioni, come la scena 3D condivisa. Ogni modifica crea una
revisione nuova e unica: anche Annulla, Ripeti, Esc (spostamento
abbandonato), l'apertura di un file e un altro progetto. Così un contorno
tenuto è sempre quello che i muri danno in quel momento. Il calcolo
geometrico è lo stesso di prima, fatto meno volte.

Test:
- `a_ceilings_room_is_walked_round_once_per_revision`: fallisce senza la
  correzione (verificato).
- `a_ceilings_outline_follows_every_change_undo_redo_and_reopening` copre:
  - muro spostato;
  - Annulla e Ripeti;
  - Esc;
  - separatore aggiunto;
  - locale spostato;
  - salvataggio e riapertura;
  - un altro progetto con gli stessi elementi;
  - contorno proprio del controsoffitto;
  - locale eliminato e ripristinato;
  - livello alzato.

## A2: pacchetto stili Standard letto una volta (commit bce2478)

Un progetto senza un pacchetto suo riceve lo Standard già letto, prestato,
invece di una nuova lettura del testo JSON. Lo Standard è incorporato nel
programma e non cambia mentre il programma gira. Chi ne chiede una copia
per modificarla (la finestra degli stili) la riceve come prima.

Test: `a_project_without_a_pack_draws_with_the_standard_read_once`. Copre
pacchetto applicato, Annulla, Ripeti, pacchetto modificato, salvataggio e
riapertura, pacchetto tolto e una copia modificata che non tocca lo
Standard. Fallisce senza la correzione (verificato).

## Pianta costruita da zero, prima e dopo

Mediane di 5 costruzioni (1 sola per 16 copie), due esecuzioni per
versione.

| Pianta | Prima | Dopo A1 | Dopo A2 |
|---|---|---|---|
| BIM 1 copia | 43-45 ms | 27-28 ms | 28 ms |
| BIM 4 copie | 231-238 ms | 145-177 ms | 127-132 ms |
| BIM 8 copie | 762-784 ms | 368-437 ms | 370-411 ms |
| BIM 16 copie | 3.033-3.088 ms | 1.580-1.747 ms | 1.345 ms |
| casa + 0 linee | 14,4-14,6 ms | 11,5-12,0 ms | 11,0-11,1 ms |
| casa + 5.000 linee | 47,5-47,8 ms | 44,5-46,0 ms | 33,3-33,7 ms |
| casa + 10.000 linee | 107-109 ms | 105-130 ms | 80,5-83,0 ms |

Le impronte del disegno sono identiche in tutte le versioni e in tutte le
esecuzioni.

## Nessuna regressione altrove: tutti i banchi

Tutti i 13 banchi (circa 90 misure) sono stati eseguiti prima e dopo.

Mediana per fotogramma:

| Scenario | Prima | Dopo |
|---|---|---|
| Progetto grande (24 copie), 1 muro | 7.635 ms | 2.698 ms (ripetizione 2.595) |
| Progetto grande, gruppo misto | 7.479 ms | 2.707 ms |
| Sposta 1000 linee su 10.000 | 120 ms | 95 ms (ripetizione 87) |
| Muri con porte e finestre | 18,3 ms | 14,1 ms |
| Muri con porte e finestre, mouse fermo | 2,4 ms | 1,2 ms |
| Zoom, pan, selezione a finestra (10.640 elementi) | 2,3 / 2,5 / 4,0 ms | 1,7 / 2,0 / 3,4 ms |
| Scena 3D dal modello (CPU) | 29,9 ms | 17,3 ms |

- Nessun banco è peggiorato oltre la variazione della macchina. Nella
  prima esecuzione i casi più alti erano +2-7%:
  - progetti da 18-109 elementi, dove A1 e A2 non entrano;
  - un caso a mouse fermo (11,4 → 12,2 ms), che nella ripetizione scende
    a 11,5 ms.
  Nella ripetizione il caso più alto è +6%: 1,04 → 1,10 ms, cioè 0,06 ms,
  a mouse fermo in un progetto vuoto. Tutti gli altri sono tra −5% e
  +3%, oppure migliori.
- Col mouse fermo il modello continua a non cambiare (0 fotogrammi su
  123).
- **Nota sulla durata totale.** La prima esecuzione "dopo" è durata
  1.042 s contro i 518 s di "prima", pur con ogni mediana migliore. Il
  tempo di ogni banco lanciato da solo e una ripetizione completa (486 s)
  hanno mostrato che si trattava di un rallentamento passeggero della
  macchina, non del programma.

## Collaudo dell'utente sul PC Windows (5 dicembre 2026)

Esito dell'utente: positivo. Nessuna anomalia funzionale, menu corretti.
Rapporto: [rapporti-utente/20261205-082757-b3c44e7-collaudo-p7a.txt](rapporti-utente/20261205-082757-b3c44e7-collaudo-p7a.txt)
(formato 5, Windows, Intel UHD, 3840 × 2160 al 150%).

**Commit dell'eseguibile.** Il rapporto indica b3c44e7, l'anteprima
3a2e2f0. Non è un errore:
- b3c44e7 è l'unione automatica che GitHub compila per una PR: 3a2e2f0
  unito alla base `volumen-linux` (31de310, invariata);
- verificato con l'API di GitHub che i due commit hanno lo stesso albero
  dei file (dae1d34), quindi lo stesso codice sorgente;
- l'anteprima `volumen-anteprima` e la copia permanente
  `volumen-anteprima-20261204-2249-3a2e2f0` vengono da quella
  compilazione (CI della PR su 3a2e2f0).

**Selezione che cambia durante la registrazione.** Nel rapporto il
trascinamento con Sposta (OSNAP acceso) ha due tratti:
- 43 fotogrammi con 0 elementi selezionati: la finestra di selezione
  degli oggetti. Interfaccia mediana 10,9 ms.
- 43 fotogrammi con 10.188 selezionati: lo spostamento vero e proprio.
  Interfaccia mediana 218 ms, p95 230.

Le medie del rapporto mescolano i due tratti (mediana 33,7 ms, p95 232):
il confronto va fatto solo sul secondo tratto, fotogramma per fotogramma.

**Confronto con il rapporto del 2 dicembre** (72133f9, stesso progetto,
casa + 10.000 linee, 10.188 selezionati, OSNAP acceso, 122 fotogrammi),
mediana per fotogramma:

| Parte | 2 dicembre (72133f9) | 5 dicembre (b3c44e7) |
|---|---|---|
| Pianta ricostruita | 101,9 ms | 79,6 ms (−22%, effetto di P-7 A) |
| Colonna di sinistra | 27,7 ms | 0,6 ms (effetto di W-1…W-3) |
| Modifica provvisoria del modello | 29,2 ms | 31,0 ms |
| Vista 2D (disegno, snap, comando) | 44,5 ms | 48,1 ms |
| Vista 3D | ~0 (non disegnata) | 83,3 ms, di cui snap 3D 52,3 |
| Interfaccia, totale | 176,6 ms | 218,0 ms |

Il totale non è confrontabile:
- nel rapporto del 2 dicembre non compare nessuna sezione della vista 3D,
  che pure esistevano già in quel codice (verificato in 72133f9): quella
  volta la vista 3D non era disegnata;
- il 5 dicembre era aperta, con un altro stile (Shaded con occlusione
  invece di Maquette);
- le parti comuni sono migliorate o uguali, entro la variazione;
- la differenza nel totale viene dalla vista 3D, e per due terzi dai suoi
  snap, ricalcolati a ogni fotogramma mentre si sposta nella pianta.
  Questo costo è stato poi esaminato con P-5.

## Cosa non è verificato

- Le misure sono su Linux, solo CPU. Sul PC dell'utente andavano provati
  (fatto il 5 dicembre, esito positivo, vedi il collaudo qui sopra):
  - l'apertura delle viste;
  - il cambio di livello;
  - lo spostamento nel progetto grande;
  - Annulla e Ripeti.
- L'interfaccia (menu, pannelli) non è toccata da A1 e A2. Il test delle
  pagine dei menu è passato (Chromium, 5 scale, 2 schermi, 2 tipi di
  bordo).
