# P-5: elaborazioni degli snap con OSNAP spento (dicembre 2026)

Autorizzato solo P-5 ([piano](analisi-2-selezioni.md), sezione P-5):
eliminare le elaborazioni degli snap che non servono quando OSNAP è spento,
solo se il beneficio è misurabile.

## Che cosa significa "OSNAP spento" in Volumen

- L'interruttore OSNAP (F3, barra di stato) è `SnapSettings::on`.
- Spento, `SnapSettings::allows` esclude ogni tipo di snap: punti,
  spigoli, guide, griglie, allineamenti, e anche Ortho e il passo, che in
  Volumen dipendono dallo stesso interruttore.
- Lo snap restituisce allora il punto libero sotto il cursore.
- Restano fuori da OSNAP e non sono stati toccati:
  - Shift e i vincoli sugli assi dei comandi;
  - l'inserimento numerico;
  - gli agganci obbligatori dei comandi (per esempio l'ospite di una
    porta).

## Che cosa restava, misurato prima di intervenire

| Elaborazione con OSNAP spento | Costo misurato | Deciso |
|---|---|---|
| Vista 3D: snap raccolti di nuovo a ogni fotogramma mentre si sposta nella pianta | 62-65 ms (casa, casa + 10.000 linee), 367-415 ms (BIM 8 copie) per fotogramma | **eliminato** |
| Pianta: ricerca dello snap vicino al cursore | 0,7 ms su 87 (casa + 10.000 linee); 4,3 ms su 2.600 (24 copie) | non toccato: sotto la variazione |
| Pianta: esclusione degli elementi in movimento | 0,1-0,5 ms | non toccato |
| Pianta: indice degli snap ricostruito | 0 volte durante il trascinamento (già eliminato da P-2) | niente da fare |

Fonti:
- i banchi esistenti (sezioni "esclusione snap" e "ricerca snap",
  OSNAP acceso e spento);
- il banco nuovo `bench_snaps_3d_beside_plan`;
- il rapporto dell'utente del 5/12: snap 3D 52 ms per fotogramma, con
  OSNAP acceso.

La vista 3D non viene disegnata nei test, che non hanno una scheda grafica.
Il banco nuovo esegue a ogni fotogramma ciò che la vista 3D esegue per i
suoi snap (`refresh_snaps_3d`).

## Intervento (commit 214211f)

Le misure "dopo" sono state prese sullo stesso codice del programma prima
di un ritocco di stile a un test, chiesto da clippy.

- Con OSNAP spento, la vista 3D tiene uno snap vuoto invece di raccogliere
  dalla scena punti e spigoli: 198.062 nella casa d'esempio, a ogni
  fotogramma.
- Riacceso OSNAP, anche a metà comando o durante un trascinamento, gli
  snap si raccolgono subito:
  - alla revisione attuale del modello;
  - con la selezione esclusa.
- Con OSNAP acceso, il codice e il comportamento sono quelli di prima.

Test:
- `snaps_3d_are_gathered_only_with_osnap_on_and_at_once_when_turned_on`
  copre:
  - Sposta di un muro (BIM) nella pianta con OSNAP spento;
  - F3 a metà comando;
  - spegnimento;
  - Esc, posizionamento, Annulla, Ripeti.
  Fallisce senza la correzione (verificato).
- `with_osnap_off_the_3d_snaps_give_the_same_point_full_or_empty`: con
  OSNAP spento, lo stesso punto con gli snap pieni o vuoti. Lo verifica
  per oltre 2.000 posizioni, con e senza punto di partenza, con Ortho e
  passo accesi o no, con Alt o senza.

Misure, mediana per fotogramma, profilo `fast`, stessa macchina:

| Caso | OSNAP | Prima | Dopo |
|---|---|---|---|
| casa, 1 muro | spento | 62-63 ms | 0,00 ms |
| casa + 10.000 linee, tutte selezionate | spento | 64-84 ms | 0,00 ms |
| BIM 8 copie, 1 muro | spento | 367-415 ms | 0,00 ms |
| casa, 1 muro | acceso | 52-86 ms | 61-63 ms |
| casa + 10.000 linee | acceso | 62-70 ms | 60-64 ms |
| BIM 8 copie, 1 muro | acceso | 346-436 ms | 340-352 ms |

Dati grezzi:
[p5-snap3d.txt](misure-grezze/p5-snap3d.txt),
[prima-p5-77838c7.txt](misure-grezze/prima-p5-77838c7.txt),
[dopo-p5-214211f.txt](misure-grezze/dopo-p5-214211f.txt).

## Nessuna regressione altrove

- Tutti i 14 banchi sono stati eseguiti prima (77838c7) e dopo (214211f),
  uno dopo l'altro sulla stessa macchina.
- La macchina di oggi varia molto. Su 98 misure, 26 risultano peggiori di
  oltre l'8%, 28 migliori di oltre l'8%, 44 entro l'8%; la mediana dei
  rapporti è 0,98.
- Ripetendo alternati prima e dopo, "Sposta i muri del piano terra" dà
  13,4-16,8 ms prima e 16,2-17,3 ms dopo: intervalli che si sovrappongono,
  con lo stesso codice eseguito.
- Questi banchi non passano dal codice cambiato: senza scheda grafica la
  vista 3D si ferma prima di arrivare agli snap.
- Il 4/12, sulla macchina precedente, la variazione tra due esecuzioni
  dello stesso codice era intorno al 5%.

## Osservazione per una decisione dell'utente (non fatto)

Anche con OSNAP **acceso** la vista 3D rifà i suoi snap a ogni fotogramma
mentre si sposta nella pianta:
- 60-350 ms per fotogramma nei banchi;
- 52 ms nel rapporto dell'utente del 5/12, cioè due terzi del costo della
  vista 3D in quel rapporto.

Si potrebbero raccogliere una volta all'inizio del comando, come già si
fa quando il comando corre nella vista 3D. Cambierebbe però che cosa
trova lo snap se il cursore passa nella vista 3D durante il comando: gli
elementi in movimento resterebbero alla posizione iniziale. È un
cambiamento del comportamento con lo snap attivo, escluso da questa
autorizzazione.

## Cosa non è verificato

- Le misure sono su Linux, senza scheda grafica. Il percorso della vista
  3D è stato emulato.
- Sul PC dell'utente vanno provati:
  - Sposta nella pianta con la vista 3D aperta, OSNAP spento e acceso;
  - F3 durante il comando;
  - i comandi nella vista 3D (muri, linee, maniglie) con OSNAP spento e
    poi acceso.
