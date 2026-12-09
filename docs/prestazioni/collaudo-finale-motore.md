# Piano di collaudo finale del motore

**Concluso il 9/12/2026 con esito positivo.** L'utente ha superato le sette verifiche obbligatorie della checklist sul suo PC; è stata pubblicata Volumen 1.0.0 stabile ([../stabile-1.0.0/README.md](../stabile-1.0.0/README.md)).

Preparato il 7 dicembre 2026 alla fine di P-6, su richiesta dell'utente.
**Parte eseguibile qui fatta il 7/12** (autorizzata dall'utente dopo il
collaudo di CG-1), sulla versione 9ee032f: esito, classificazione delle
criticità e checklist per il PC in
[collaudo-finale-esito.md](collaudo-finale-esito.md). Resta la checklist
sul PC dell'utente. Serve a decidere, dopo P-6, se il motore è
pronto per una versione stabile. Ogni punto dice cosa provare, cosa ci si
aspetta e dove sono i dettagli.

Si prova con l'anteprima permanente di P-6 (o con quella che l'utente
indicherà) e, per confronto, con le copie permanenti delle anteprime
precedenti. Ogni anomalia va annotata con: progetto, vista, comando,
stile, configurazione grafica, e se possibile un video o un rapporto di
diagnostica (formato 6).

## 0. Stato per la versione stabile (aggiornato il 7/12 dopo il collaudo di CG-1)

Riassunto per decidere, dopo il collaudo, se pubblicare la versione
stabile. Dettagli nelle sezioni seguenti e in
[../difetti-prioritari.md](../difetti-prioritari.md).

**Difetti bloccanti per la versione stabile**
- Nessun difetto aperto noto.
- **CG-1** collaudata con esito positivo il 7/12.
- **DF-1** (due clic per lo Snap) e **DF-3** (salvataggio durante un
  comando): corretti, provati dai test e in parte dall'utente (P-6 punto
  4; B-1); manca la prova finale sul PC (checklist, voci 1–3). Se uno di
  questi non la supera, è bloccante.

**Difetti non bloccanti** (nessun danno al progetto; annotati)
- **CG-1, limiti residui:** uno spigolo coperto solo in parte da una
  faccia uguale di un altro elemento (elementi sovrapposti per un tratto)
  si disegna intero; nella casa d'esempio solo in punti non visibili. Con
  le giunzioni accese, e negli altri stili, le cuciture interne di una
  faccia divisa in pezzi possono restare visibili come linee corte.
- Punto 11 del collaudo di P-6 (DirectX 12 e OpenGL): non riportato
  dall'utente; da provare con il §3.
- OS-1 e OS-3: vedi "questioni dei singoli comandi".

**Limiti di prestazione noti** (funzionano, più lenti; §2)
- Offset e Specchia di muri, copie con Ctrl di elementi BIM: pianta e 3D
  interi a ogni movimento.
- Rotazioni ampie che cambiano le stanze: pianta intera.
- Primo fotogramma di un comando nei progetti grandi.
- Sezioni, prospetti secondari e viste 3D software: aggiornati alla
  conferma, non in tempo reale.
- Colonna delle proprietà: durante un comando, valori del fotogramma
  precedente.
- Vista 3D rifatta intera in White Model e Maquette con le giunzioni
  spente: la ricerca delle giunzioni costa circa 0,1 s sulla casa
  d'esempio e 1,2 s su BIM 24 (misura di CG-1, questa macchina,
  versione ottimizzata); invariata da CG-1. Durante i comandi (B-4)
  riguarda solo i pezzi vicini.

**Verifiche non eseguibili nell'ambiente di sviluppo**
- Scheda grafica vera, DirectX 12, OpenGL, altre schede grafiche.
- Scala di Windows diversa, WebView2 vero, schermo a 165 Hz, mouse
  vero, latenza fisica, progetti reali dell'utente.

**Questioni da affrontare perfezionando i singoli comandi**
- **OS-1:** Specchia rifiuta il gruppo misto del piano terra ("references
  missing element"), che Sposta, Ruota e Scala accettano.
- **OS-3:** Offset non accetta linee, polilinee e disegni DXF.
- Offset, Specchia e copie con Ctrl di elementi BIM senza anteprima
  locale (oggi rifanno tutto: limite di prestazione sopra).

## 1. Difetti e osservazioni ancora aperti o da collaudare

| Codice | Che cosa provare | Esito atteso |
|---|---|---|
| **DF-1** (due clic per lo Snap) | Nel progetto BIM grande, molti clic rapidi su punti Snap durante Sposta, Linea, Muro; anche con il mouse appena mosso | ogni clic prende il punto Snap mostrato, al primo clic. Il diagnostico registra gli eventuali episodi |
| **DF-3** (salvataggio durante un comando) | Ctrl+S e chiusura del programma con Sposta in corso; riaprire | il progetto riaperto è quello confermato, senza la posizione provvisoria |
| **OS-1** (Specchia e gruppo misto) | Specchia sul gruppo misto del piano terra della casa d'esempio | oggi rifiuta ("references missing element"): solo verificare che non danneggi il progetto; la correzione non è autorizzata |
| **OS-2** (corretta in P-6) | vedi §4 | la pianta segue il cursore nello stesso fotogramma |
| **OS-3** (Offset e linee di disegno) | Offset su linee, polilinee, DXF | oggi non le accetta: solo annotare; rinviato ai comandi CAD |
| **CG-1** (giunzioni in White Model, **corretta** il 7/12) | l'elenco in [cg1-risultati.md](cg1-risultati.md), §7: White Model e **Maquette**, giunzioni spente e accese, casa d'esempio e BIM grande, durante i comandi, viste salvate e PDF | nessun tratto della linea di solaio con le giunzioni spente; tutti gli spigoli veri presenti; gli altri stili invariati |

## 2. Limiti noti delle copie e dei casi BIM

Questi casi funzionano, ma sono **più lenti** perché rifanno tutto, come
prima di B-3 e B-4. Il collaudo serve a dire se il ritardo è accettabile.

| Caso | Che cosa succede | Che cosa provare |
|---|---|---|
| Offset e Specchia di muri, copie con Ctrl di elementi BIM | pianta intera e 3D intero a ogni movimento | BIM 8 e BIM 24: fluidità del cursore e ritardo della pianta e del 3D |
| Rotazioni ampie (un muro portato lontano, stanze che cambiano) | pianta intera | Ruota di 90° e 180° su un muro che chiude stanze |
| Progetti piccoli | tutto rifatto (è il caso più rapido) | casa d'esempio: nessun ritardo visibile |
| Primo fotogramma di un comando | lento nei progetti grandi (prepara il fondo) | BIM 24: tempo tra il primo movimento e la prima anteprima |
| Sezioni, prospetti secondari, viste 3D software | aggiornati come prima (non seguono il cursore in tempo reale) | che si aggiornino alla conferma e restino corretti |
| Colonna delle proprietà | durante un comando mostra i valori dell'anteprima del fotogramma precedente (disegnata prima della pianta) | solo verificare che a mouse fermo i valori siano giusti |

## 3. Configurazioni grafiche

La scheda grafica si sceglie all'avvio con la variabile d'ambiente
`WGPU_BACKEND` (da impostare prima di avviare Volumen, per esempio in un
file `.bat`: `set WGPU_BACKEND=dx12` e poi `Volumen.exe`). Valori:
`vulkan`, `dx12`, `opengl`. Senza variabile, il programma sceglie da
solo (sul PC dell'utente: Vulkan). Il rapporto di diagnostica scrive la
configurazione realmente usata (riga "Presentazione").

Per ogni configurazione, la stessa breve sequenza: apertura della casa
d'esempio e di BIM 8; zoom e pan rapidi in pianta; Sposta di un muro;
maniglia di un muro; orbita 3D; stili Shaded, White Model, Maquette;
rapporto di diagnostica alla fine.

| Configurazione | Note |
|---|---|
| Vulkan (oggi in uso) | riferimento |
| DirectX 12 | coda di presentazione rispettata esattamente (1 fotogramma) |
| OpenGL | la coda non si può impostare; il 3D deve funzionare senza errori bloccanti (eventuali errori nel registro attività) |
| Scala di Windows 100%, 125%, 150%, 200% | spessori, testi, maniglie, Snap allineati al cursore |
| Schermo a 60 Hz e a 165 Hz | fluidità; sul portatile, con e senza alimentatore |
| Scheda integrata e scheda dedicata (se disponibile) | stesso aspetto; tempi nel rapporto |

## 4. Verifiche di P-6

Vedi l'elenco di collaudo in [p6-risultati.md](p6-risultati.md), §8.
Ripeterle, se possibile, in almeno due configurazioni del §3.

## 5. Verifiche trasversali (nessuna regressione)

Come in [menu-regressione-analisi.md](menu-regressione-analisi.md),
fase 3:
- menu, sottomenu, menu contestuali, suggerimenti, finestre, pannelli;
- selezione, Snap, zoom e pan in 2D e 3D, mouse fermo;
- Annulla e Ripeti, finestre con Salva/Annulla, ripetizione dei comandi
  (Invio, clic destro breve);
- import DXF; salvataggio e riapertura del progetto; file di versioni
  precedenti;
- progetti piccoli, medi e grandi.

## 6. Esito

Parte eseguibile nell'ambiente di sviluppo: tutto superato, nessun
difetto nuovo ([collaudo-finale-esito.md](collaudo-finale-esito.md)).
Sul PC dell'utente: da compilare dopo la checklist (§11 dell'esito). La versione stabile si
pubblica solo con l'autorizzazione esplicita dell'utente.
