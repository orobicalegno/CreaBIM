Prima versione stabile di **Volumen**, CAD/BIM in Rust derivato da CreaBIM (GPL).
Chiude la roadmap di ottimizzazione generale del motore (28 novembre – 7 dicembre 2026),
dedicata alla fluidità interattiva: immediatezza, precisione e sensazione di controllo del disegno.

## Scaricare e avviare (Windows 10/11, 64 bit)

1. Scaricare `Volumen-windows-x64.zip` qui sotto, in **Assets**.
2. Facoltativo, ma consigliato: controllare l'impronta. In PowerShell, nella cartella del file:
   `Get-FileHash .\Volumen-windows-x64.zip`
   Il risultato deve essere:
   `8B1814A024CC0E28CB4E85D731E05FFC5EE1EE5223CC68467A9490B46F9B470C`
3. Estrarre lo zip in una cartella propria e avviare `Volumen.exe`. Non serve installare niente.

| File | SHA-256 |
|---|---|
| `Volumen-windows-x64.zip` | `8b1814a024cc0e28cb4e85d731e05ffc5ee1ee5223cc68467a9490b46f9b470c` |
| `Volumen.exe` (dentro lo zip) | `6184b938bfe8642d97ca0f83e9a973360c8dda490afd7b0912861fb505d98aa7` |
| `volumen-cli.exe` (dentro lo zip) | `822dabb73520c7ec8e7bdfed1d0d8c50e252f926da8ee363c6bd02d9d931cee3` |

## Origine (nessuna ricompilazione)

- Codice: commit **9ee032fd779823cefda88c0b1d3d2692add6a527** (tag `stabile-volumen-1.0.0`).
- Pacchetto: **lo stesso file**, byte per byte, dell'anteprima collaudata
  [`volumen-anteprima-20261207-1707-9ee032f`](https://github.com/orobicalegno/CreaBIM/releases/tag/volumen-anteprima-20261207-1707-9ee032f).
  Non è stato ricompilato.
- La CI l'ha compilato dal commit di unione **21f0157**, che ha gli stessi identici file di 9ee032f.
  Per questo "Informazioni" e i rapporti di diagnostica mostrano 21f0157: è normale.
- Il numero di versione interno del programma è ancora 1.1.2, ereditato da CreaBIM. Il nome della versione è Volumen 1.0.0.

## Collaudi superati

**Automatici, sul commit 9ee032f:**
- formattazione e controlli del codice (`cargo fmt`, `cargo clippy -D warnings`): superati;
- `cargo test --workspace`: **1.225 test superati, 0 falliti**; 33 banchi delle prestazioni lanciati a parte, con prestazioni confermate;
- prove dei menu web: 5 scale × 2 schermi × 2 bordi;
- CI completa su Linux e Windows: IFC validato, PDF, formato JSON, script di pubblicazione.

**Manuali, sul PC Windows dell'utente:**
- fasi collaudate con esito positivo: B-1, B-S, B-2, B-3, B-4, B-5, P-6, CG-1 e menu;
- **collaudo finale del motore: tutte le sette verifiche obbligatorie superate**:
  1. DF-1: in un progetto BIM grande ogni clic prende al primo colpo il punto Snap mostrato;
  2. DF-3: salvando o chiudendo durante un comando non confermato, il progetto conserva solo il lavoro confermato;
  3. la copia di recupero, dopo una chiusura forzata, contiene solo il lavoro confermato;
  4. i progetti veri salvati con versioni precedenti si aprono, si salvano e si riaprono uguali;
  5. l'import DXF di un disegno vero funziona; un primo problema di scala dipendeva dalle unità del file di origine, non dal programma;
  6. fogli e PDF sono uguali a quelli delle versioni precedenti;
  7. OS-1: dopo il rifiuto di Specchia sul gruppo misto, il progetto si salva e si riapre uguale.

Dettagli in
[collaudo-finale-esito.md](https://github.com/orobicalegno/CreaBIM/blob/4a0a6780c6ca0c13845038d851f0421550f50045/docs/prestazioni/collaudo-finale-esito.md)
e [riepilogo-misure.md](https://github.com/orobicalegno/CreaBIM/blob/4a0a6780c6ca0c13845038d851f0421550f50045/docs/prestazioni/riepilogo-misure.md).

## Limiti noti (nessuno danneggia il progetto)

- **Prestazioni:**
  - Offset, Specchia e copie con Ctrl di elementi BIM ricalcolano pianta e 3D interi a ogni movimento; nei progetti grandi sono lenti;
  - il primo fotogramma di un comando, nei progetti grandi, è lento;
  - sezioni e prospetti secondari si aggiornano alla conferma, non durante il movimento;
  - durante un comando, la colonna delle proprietà mostra i valori del fotogramma precedente.
- **Grafica (CG-1, limiti residui):**
  - uno spigolo coperto solo in parte da una faccia uguale si disegna intero;
  - con le giunzioni accese possono restare brevi cuciture interne.
- **Comandi:**
  - OS-1: Specchia rifiuta un gruppo misto di tutto un piano ("references missing element"); il progetto non si danneggia;
  - OS-3: Offset non accetta linee, polilinee e disegni DXF.
- **Linux:** questa versione stabile è **solo per Windows**. Sul pacchetto Fedora i menu si aprono con zone nere (LX-1, non corretto).

## Configurazioni grafiche non ancora verificate

Verificato sul PC Windows dell'utente, con la sua scheda grafica, la sua scala di Windows e il motore grafico scelto in automatico. **Non** verificati:
- DirectX 12 e OpenGL;
- schede grafiche diverse;
- altre scale di Windows;
- monitor ad alta frequenza (165 Hz: solo in parte);
- latenza fisica misurata con strumenti;
- Linux.

## Tornare a questa versione in caso di regressioni

1. Scaricare di nuovo questo zip, oppure la copia identica nell'anteprima permanente indicata sopra.
2. Controllare l'impronta con `Get-FileHash`.
3. Estrarlo in una cartella separata, per esempio `Volumen-stabile`, e avviare `Volumen.exe`. Impostazioni e progetti non vengono toccati.
4. Un progetto salvato con una versione più recente può non aprirsi qui se usa novità. Prima di cambiare versione, conservarne una copia salvata con questa.

Il tag `stabile-volumen-1.0.0` è protetto: non si può spostare né cancellare. La procedura completa, anche per lo sviluppo, è nella documentazione della versione (`docs/stabile-1.0.0/`).
