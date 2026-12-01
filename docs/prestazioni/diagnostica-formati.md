# Formati dei rapporti di diagnostica

Ogni rapporto dal 1/12/2026 ha in testa la riga `Formato del rapporto: 2`.
I rapporti senza quella riga sono di formato 1 (anteprime da 3d42c70 a
0df182a, cioè quelli in [rapporti-utente/](rapporti-utente/)). Restano
validi: questa pagina dice come confrontarli.

## Cosa è cambiato nel formato 2

| Voce | Formato 1 | Formato 2 |
|---|---|---|
| FPS | 1000 / mediana del tempo tra fotogrammi di **tutta** l'interazione: selezione, Sposta e quello che viene dopo, mescolati | **Per fase.** Gli FPS reali di una fase = (fotogrammi − 1) / durata, su ogni tratto continuo della fase. Il valore del formato 1 resta nella sezione "Tutta l'interazione, fasi mescolate", con lo stesso calcolo |
| Fasi | non c'erano | ogni fotogramma ha la sua: **fuori comando**, **comando in attesa** (Sposta prima del punto base), **avvio del trascinamento** (il clic del punto base), **trascinamento** (qualcosa segue il mouse: Sposta, Ruota, maniglie, un muro o una linea in disegno), **conclusione** (il clic che posa, oppure Esc). Il trascinamento distingue mouse in movimento e mouse fermo |
| OSNAP, selezionati, comando | solo alla **fine** della registrazione | per **ogni** fotogramma (colonne `fase;osnap;selezionati;comando`); il riepilogo dice quanti fotogrammi di trascinamento avevano OSNAP acceso o spento, quanti elementi erano selezionati e quali comandi erano attivi. Le sezioni "Progetto" e "Impostazioni" restano lette alla fine, e ora lo dicono |
| "Pannello proprietà [frame: properties on]" | **etichetta sbagliata**: quel cronometro va dall'inizio della colonna di destra alla fine del fotogramma, e comprende le viste | non c'è più. **Colonna di destra** [right column] = `frame: properties on` − `frame: areas on`: intestazione, azioni e scheda. **Proprietà: solo il contenuto della scheda** [properties] |
| Altre sezioni | — | aggiunte: vista 2D (`planview::show`), menu e barre (`web_panels`), colonna di sinistra (`left_state`) |
| Sezioni | su tutta l'interazione | prima **solo il trascinamento col mouse in movimento**, poi tutta l'interazione come nel formato 1 |

Le colonne del formato 1 nella tabella dei fotogrammi restano al loro
posto (le prime dieci): gli script di
[prove/analisi-rapporti/](prove/analisi-rapporti/) leggono entrambi i formati.

## Come confrontare un rapporto di formato 2 con uno di formato 1

- **Latenza interna e FPS del trascinamento:** nel formato 1 si ricavano
  con `python3 prove/analisi-rapporti/fps_del_trascinamento.py
  rapporto.txt`, che isola i fotogrammi con la modifica provvisoria. Nel
  formato 2 sono nella riga "trascinamento" della sezione [Fasi]. È lo
  stesso calcolo; il formato 2 conta anche i trascinamenti senza modifica
  del modello (un muro in disegno).
- **Colonna di destra:** nel formato 1 si ottiene sottraendo, per ogni
  fotogramma, `frame: areas on` da `frame: properties on` (lo fa
  `prove/analisi-rapporti/tutte_le_sezioni.py`).
- **FPS "durante l'interazione" del formato 1:** nel formato 2 sono nella
  sezione "Tutta l'interazione, fasi mescolate", con lo stesso nome del
  metodo. Non vanno confrontati con gli FPS del trascinamento.

## Limiti noti

- Il primo fotogramma registrato dopo aver acceso la diagnostica non ha un
  fotogramma precedente: se il trascinamento era già in corso risulta
  "avvio del trascinamento". Conviene accendere la diagnostica e premere
  Registra **prima** di cominciare il comando, come dice
  [collaudo.md](collaudo.md).
- I fotogrammi che il pannello chiede ogni mezzo secondo mentre registra
  non hanno input: risultano "fuori comando", non sono interazione, e non
  entrano nelle statistiche.
