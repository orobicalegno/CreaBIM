# P-6: immediatezza tra cursore, comandi e grafica (risultati)

Autorizzata dall'utente il 7 dicembre 2026, come ultima fase di
ottimizzazione del motore. Fatta il 7 dicembre. **Collaudata con esito
positivo** il 7 dicembre sul PC dell'utente (dieci verifiche superate,
§9; anteprima di riferimento `volumen-anteprima-20261207-1217-d74397c`).

## 1. In breve

- **Causa principale trovata e corretta (OS-2).** Durante i comandi e le
  maniglie la pianta disegnava l'anteprima del fotogramma precedente:
  il programma prendeva il disegno *prima* di leggere il cursore e
  aggiornare l'anteprima. Ora la pianta prepara prima tutto ciò che
  dipende dal cursore (comando, maniglie, Snap, clic) e disegna il
  modello per ultimo, con l'anteprima di quel fotogramma. Nel banco: la
  pianta indietro in **0 fotogrammi su 40** (prima 32/40 nella casa,
  40/40 in BIM 8).
- **Seconda causa corretta: il 3D partiva un fotogramma tardi** quando la
  vista 3D è disegnata prima della pianta. Ora il lavoro del 3D per la
  nuova anteprima comincia alla fine dello stesso fotogramma. Nel banco,
  a mouse fermo il 3D si allinea in **187–460 ms invece di 595–1019 ms**
  (BIM 8) e in **374–437 ms invece di 4–5,7 s** (BIM 24).
- **La coda dei fotogrammi era già minima.** Il programma presenta con
  VSync e al massimo **1** fotogramma in coda (non 2, come scritto per
  errore nell'analisi del 3 dicembre: corretto). Non è stata cambiata.
- Nessuna impostazione grafica cambiata. Il rapporto di diagnostica ora
  scrive la configurazione **realmente** usata (prima scriveva un testo
  fisso e sbagliato).
- Interruttore nella diagnostica: **"Anteprima allineata al cursore
  (P-6)"**, acceso di serie; spento, il programma si comporta com'era
  prima.

## 2. Che cosa è stato misurato, tenendo distinte le cose

| Grandezza | Come | Risultato |
|---|---|---|
| Tempo CPU per fotogramma | banco (Linux, 4 processori, profilo `fast`) e rapporto di diagnostica dell'utente | invariato da P-6 (stesse medie con P-6 spento e acceso, entro la variabilità) |
| Tempo GPU | non misurabile qui (scheda software); il rapporto dell'utente non lo riporta (Intel UHD con Vulkan non dà i tempi) | **non misurato** |
| Frequenza di aggiornamento dell'interfaccia | rapporto dell'utente (20261206, c366c28) | intervallo mediano 6,1 ms (165 Hz) |
| Frequenza di aggiornamento della geometria | banco: in quanti fotogrammi la pianta e il 3D mostrano l'anteprima del cursore di quel fotogramma | pianta: prima un fotogramma indietro quasi sempre, ora mai; 3D: vedi §5 |
| Latenza interna (dall'ingresso del mouse all'invio del fotogramma) | rapporto dell'utente | circa 5 ms; attesa del VSync circa 1 ms |
| Latenza fisica (dal mouse alla luce dello schermo) | servirebbe uno strumento esterno (fotocamera veloce o sensore) | **non misurata** |

**Interfaccia fluida non vuol dire geometria che segue.** Prima di P-6
l'interfaccia era già a 165 fotogrammi al secondo, ma la pianta
disegnata in ciascun fotogramma era quella del cursore di un fotogramma
prima. P-6 cambia la seconda cosa, non la prima.

## 3. Le cause, una per una

| Punto richiesto | Che cosa si è trovato | Intervento |
|---|---|---|
| Ritardo di un fotogramma dell'anteprima (OS-2) | il disegno della pianta preso prima di aggiornare l'anteprima | **corretto** (§4) |
| Latenza mouse → oggetto | la stessa causa: l'oggetto era un fotogramma dietro al cursore | **corretto** (§4) |
| Coda dei fotogrammi e VSync | 1 fotogramma in coda al massimo (`LOW_LATENCY` di eframe); attesa del VSync misurata circa 1 ms sul PC dell'utente | nessuno: già al minimo. Il rapporto ora la scrive com'è |
| Posizioni del cursore superate | i lavori in sottofondo (pianta e 3D) tengono solo l'ultima richiesta: una posizione superata non viene mai finita né mostrata | nessuno: già corretto |
| Sincronia anteprima 2D/3D | il 3D (B-4) è calcolato in sottofondo e arriva dopo la pianta per costruzione; partiva un fotogramma in ritardo se la vista 3D è disegnata prima della pianta | **corretto** l'avvio (§4); il ritardo del calcolo resta (§7) |
| Ritardo residuo del 3D durante e dopo il movimento | vedi riga sopra; nei progetti piccoli il 3D si rifà intero | §5 e §7 |
| Acquisizione dello Snap e clic | lo Snap è calcolato e mostrato nello stesso fotogramma; il clic prende il punto alla pressione (DF-1, B-0). Con P-6 anche il risultato del clic (conferma) è disegnato nel fotogramma del clic | nessuno in più |
| Maniglie | stessa causa di OS-2 | **corrette** con OS-2 (test con trascinamento di una maniglia) |
| Zoom, pan, orbita 3D | la vista è letta prima di disegnare, nello stesso fotogramma; B-5 disegna con la scheda grafica | nessuno: test che lo verifica (§6) |

## 4. Gli interventi

1. **Pianta nello stesso fotogramma** (`planview.rs`, `app.rs`). La
   funzione che disegna la vista lascia un "segnaposto" dove andava il
   disegno del modello, fa tutto il resto (comando, maniglie, Snap,
   clic, quote provvisorie), poi il programma prende il disegno
   aggiornato e lo dipinge nel segnaposto. L'ordine di sovrapposizione
   resta identico (il modello sotto, maniglie e marcatori sopra). Se il
   disegno non è cambiato nel frattempo non si rifà niente.
2. **3D avviato alla fine del fotogramma** (`app.rs`, `kick_3d`). Se in
   quel fotogramma l'anteprima è cambiata e la vista 3D è aperta, il
   lavoro in sottofondo (B-4) per la nuova anteprima comincia subito,
   invece che all'inizio del fotogramma dopo.
3. **Diagnostica** (`diag.rs`, `diagui.rs`). La riga "Presentazione" del
   rapporto scrive modo, coda e sistema grafico realmente usati (letti
   all'avvio dalla scheda grafica); nuovo interruttore e nuova riga
   nelle impostazioni del rapporto.

Nessuna impostazione della scheda grafica è cambiata.

### Sistema grafico (Vulkan, DirectX 12, OpenGL)

Il sistema grafico si può scegliere all'avvio con la variabile
`WGPU_BACKEND` (`vulkan`, `dx12`, `opengl`). La coda di 1 fotogramma è
rispettata esattamente con DirectX 12; con Vulkan il driver può tenerne
una in più se il numero minimo di immagini lo richiede; con OpenGL non si
può impostare. Il rapporto di diagnostica lo segnala.

## 5. Misure (banco, prima = P-6 spento, dopo = P-6 acceso, a turni)

Sposta di un muro, 40 fotogrammi a ritmo fisso (60 e 165 al secondo), con
il 3D disegnato dopo e prima della pianta. Linux, 4 processori, scheda
software, profilo `fast`. Dati grezzi:
`misure-grezze/p6-banco.txt`.

| Progetto, Hz, 3D | Pianta indietro (P-6 spento → acceso) | 3D allineato a mouse fermo (spento → acceso) |
|---|---|---|
| Casa 60, dopo | 32/40 → 0/40 | 202 → 287 ms |
| Casa 60, prima | 32/40 → 0/40 | 220 → 237 ms |
| Casa 165, dopo | 32/40 → 0/40 | 271 → 318 ms |
| Casa 165, prima | 32/40 → 0/40 | 208 → 225 ms |
| BIM 8 60, dopo | 40/40 → 0/40 | 636 → 239 ms |
| BIM 8 60, prima | 40/40 → 0/40 | 1019 → 460 ms |
| BIM 8 165, dopo | 40/40 → 0/40 | 595 → 187 ms |
| BIM 8 165, prima | 40/40 → 0/40 | 945 → 237 ms |
| BIM 24 60, dopo | 38/40 → 0/40 | 4605 → 437 ms |
| BIM 24 60, prima | 38/40 → 0/40 | 4078 → 393 ms |
| BIM 24 165, dopo | 38/40 → 0/40 | 4358 → 376 ms |
| BIM 24 165, prima | 38/40 → 0/40 | 5693 → 374 ms |

- **Casa:** il 3D a mouse fermo oscilla molto tra un giro e l'altro.
  Ripetuto altre due volte: 168–439 ms con P-6 spento, 202–389 ms
  acceso (mediane dei tre giri: 237 e 275 ms). La differenza sta dentro
  la variabilità; **non è dimostrato né un miglioramento né un
  peggioramento**. Nella casa il 3D si rifà intero (limite noto di B-4).
  Da guardare nel collaudo con l'interruttore.
- **BIM 8:** in questo banco il muro viene spostato lontano e la pianta
  si rifà intera (stesso tempo con la ricostruzione locale B-3 spenta):
  per questo il tempo CPU per fotogramma è circa 600 ms, molto più dei
  ~100 ms delle misure di B-3, dove gli spostamenti erano piccoli. Non
  dipende da P-6 (uguale spento e acceso). Il disegno su scheda grafica
  (B-5) non c'entra (provato spegnendolo).
- **BIM 8 e BIM 24, perché a mouse fermo il guadagno è così grande:**
  con P-6 spento, quando il mouse si ferma la pianta è ancora un
  fotogramma indietro e serve un altro fotogramma intero per allinearla
  (in BIM 24 circa 4 s, perché in questo scenario la pianta si rifà
  intera). Con P-6 il fotogramma del movimento è già quello giusto: dopo
  restano solo fotogrammi leggeri, in attesa del 3D. Il tempo di un
  singolo fotogramma durante il movimento non cambia (CPU circa 4–5 s in
  BIM 24 in entrambi i modi, dentro la variabilità).

## 6. Test e prove inverse

Nuovi test (`crates/creabim-app/src/p6_tests.rs`):
- `the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in`: con e
  senza B-5, su un muro della casa, un muro a strati e una linea; ogni
  fotogramma del comando, la conferma col clic, il trascinamento di una
  maniglia: la pianta disegnata è l'intera pianta del modello di quel
  fotogramma.
- `off_the_plan_shows_the_preview_of_the_frame_before`: con P-6 spento,
  il comportamento di prima.
- `still_and_in_zoom_and_pan_the_plan_paints_the_same`: a mouse fermo,
  in zoom e in pan, P-6 acceso e spento dipingono esattamente le stesse
  forme nello stesso ordine (con e senza B-5, carta chiara e scura, con
  selezione, con un comando in attesa).
- `the_3d_pieces_start_in_the_frame_the_preview_moves`: con P-6 il
  lavoro 3D parte nel fotogramma del movimento.

**Test cambiati apposta** (il comportamento cambia di proposito, nessuno
indebolito):
- `the_plan_follows_the_preview_one_frame_late` (B-0) e
  `made_from_the_fondo_the_plan_still_follows_a_frame_late` (B-2):
  fissavano il ritardo; ora lo provano con P-6 spento.
- `what_a_command_moves_is_drawn_as_made_afresh` (B-5): girava solo nel
  vecchio modo e presupponeva il ritardo. Ora gira con P-6 spento (i
  controlli di prima, invariati) e acceso. Con P-6 acceso controlla in
  più: il fotogramma del movimento usa il disegno tenuto sulla scheda
  più i soli pezzi cambiati; la pianta di quel fotogramma è identica a
  una rifatta da zero; il fotogramma seguente è identico, finestra
  intera, a uno rifatto da zero. La colonna delle proprietà è esclusa
  solo nel confronto del fotogramma del movimento, perché è disegnata
  prima della pianta e mostra i valori del fotogramma precedente (§7).

**Prove inverse** (codice rotto apposta, il test deve fallire):
vedi §6.1.

### 6.1 Esito delle prove inverse

| Guasto messo apposta | Test che fallisce |
|---|---|
| Con P-6 acceso, la pianta dipinta col disegno preso prima del cursore | `the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in` |
| Il 3D non avviato a fine fotogramma | `the_3d_pieces_start_in_the_frame_the_preview_moves` |
| Le forme disegnate dopo il modello (maniglie, marcatori) perse | `still_and_in_zoom_and_pan_the_plan_paints_the_same` |
| Ordine rotto: il modello dipinto sopra maniglie e marcatori | `still_and_in_zoom_and_pan_the_plan_paints_the_same` |
| P-6 spento in tutto il test principale | `the_plan_shows_the_preview_of_the_frame_the_pointer_moved_in` |

In ogni caso gli altri test di P-6 restano verdi: ciascun guasto è
preso dal test che lo riguarda. Dopo ogni prova il codice è stato
rimesso com'era (controllato byte per byte). Uscita completa:
`misure-grezze/p6-prove-inverse.txt`.

## 7. Limiti residui e cose non verificate

- **Non provato su una scheda grafica vera**, né su Windows con le sue
  scale, né con DirectX 12 o OpenGL: solo con la scheda software di
  Linux.
- **Latenza fisica e tempo GPU non misurati.**
- **Colonna delle proprietà:** durante un comando mostra i valori
  (per esempio le coordinate del muro) dell'anteprima del fotogramma
  precedente, perché è disegnata prima della pianta. Non toccata: è
  un'informazione numerica, a mouse fermo è giusta. Prima di P-6 era
  indietro anche la pianta.
- **3D:** il calcolo in sottofondo resta (B-4); nei progetti piccoli e
  nelle copie il 3D si rifà intero. Il 3D arriva quindi dopo la pianta,
  di alcuni fotogrammi.
- Sezioni e prospetti secondari: aggiornati come prima.

## 8. Collaudo sul PC dell'utente

Anteprima: quella pubblicata con P-6 (link nel messaggio). Per ogni
punto, provare anche con l'interruttore **"Anteprima allineata al
cursore (P-6)"** spento, per confronto (finestra Diagnostica).

1. **Sposta un muro nella casa d'esempio**, muovendo il mouse a scatti e
   in modo continuo: il muro, i muri collegati, le quote e le stanze
   stanno sotto il cursore, senza "inseguire".
2. **Lo stesso in BIM 8** (Diagnostica, progetti di prova): la pianta
   può essere lenta, ma ciò che compare corrisponde sempre all'ultima
   posizione del cursore.
3. **Maniglia di un muro**: trascinare la maniglia centrale e quella di
   un estremo: il muro segue senza ritardo visibile.
4. **Snap e clic**: durante Sposta, fermarsi su un punto Snap e cliccare
   subito: il punto preso è quello del marcatore; il risultato della
   conferma compare subito, senza un fotogramma intermedio sbagliato.
5. **Pianta e 3D affiancati**: Sposta un muro con la vista 3D aperta;
   il 3D segue con un piccolo ritardo, e a mouse fermo si allinea in
   fretta (in BIM 8 più in fretta di prima).
6. **Zoom, pan e orbita**: rotellina veloce e lenta, pan con il tasto
   centrale, orbita 3D: come dopo B-5 (nessun cambiamento atteso).
7. **Mouse fermo**: nessun lavoro continuo (ventola e processore a
   riposo come prima).
8. **Menu, sottomenu, menu contestuali, suggerimenti, pannelli**: come
   prima.
9. **Annulla, Esc, Ctrl+Z, Ctrl+Y** durante e dopo Sposta: come prima.
10. **Rapporto di diagnostica** alla fine: la riga "Presentazione" dice
    il sistema grafico e la coda reali; la riga "Anteprima allineata al
    cursore (P-6)" il suo stato.
11. (Facoltativo) Avvio con `WGPU_BACKEND=dx12` e poi `opengl`: il
    programma parte e disegna; il rapporto lo conferma.

## 9. Esito del collaudo (7 dicembre)

L'utente ha collaudato l'anteprima
`volumen-anteprima-20261207-1217-d74397c` sul suo PC: **tutte e dieci le
verifiche (punti 1–10) superate**. Il punto 11 (avvio con DirectX 12 e
OpenGL), facoltativo, non è stato riportato: resta nel piano di
collaudo finale ([collaudo-finale-motore.md](collaudo-finale-motore.md)).

Con questo collaudo l'utente considera **conclusa la roadmap di
ottimizzazione generale del motore**. Prima della versione stabile ha
autorizzato soltanto la correzione di CG-1.
