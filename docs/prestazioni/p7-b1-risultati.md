# P-7 fase B-1: anteprima fuori dal progetto (5 dicembre 2026)

Autorizzazione dell'utente (5/12): "Procedi con DF-3, il completamento
di B-0 e successivamente B-1, come da autorizzazione precedente."

Tutto ciò che segue è verificato **nel banco senza interfaccia** (egui
senza finestra, solo la pianta, eventi del mouse simulati) e con i test
di `creabim-core`. **Non verificato:** la vista 3D (maniglie in 3D,
spingi/tira, il cursore che passa dalla pianta al 3D durante un
comando), il PC dell'utente.

## 1. Che cosa cambia

Prima, durante Sposta, Ruota, Scala, Specchia, Offset, le copie con Ctrl
e il trascinamento delle maniglie, la posizione provvisoria era
**scritta nel progetto** come passo di annullamento, tolto e rifatto a
ogni fotogramma. Ora:
- il progetto tiene solo ciò che è **confermato**;
- l'anteprima è una **copia del progetto** con la modifica dentro
  (`Document::preview`), rifatta solo quando l'anteprima cambia;
- le viste (pianta, sezioni, 3D, snap) disegnano l'anteprima, con lo
  stesso codice di prima: il disegno è identico per costruzione;
- al clic (o al rilascio della maniglia, o con Invio) l'anteprima
  diventa il progetto, **esattamente** com'era mostrata, in un solo
  passo di annullamento; con Esc viene buttata;
- il salvataggio (anche automatico e la copia di recupero) scrive
  sempre il progetto confermato; qualunque modifica confermata, Annulla
  o Ripeti chiude l'anteprima costruita sul progetto di prima;
- un'anteprima che nessun comando mostra più (per esempio dopo un
  errore interno) viene tolta all'inizio del fotogramma successivo.

Non cambiano: Duplica (la copia entra nel progetto all'inizio, come
prima, con il suo passo che Esc toglie: DF-2 la tiene fuori dal
salvataggio automatico); i trascinamenti di note, quote e testi (passi
uniti, come prima); il ritardo di un fotogramma della pianta (OS-2,
fissato da un test).

Unica differenza visibile prevista: durante il comando la barra di
stato non mostra più "Move. Ctrl+Z to undo." a ogni fotogramma (non
c'è un passo da annullare finché non si conferma); lo mostra al clic.

## 2. Interruttore "anteprima classica" (decisione D5)

Nel pannello di diagnostica: "Anteprima classica (com'era prima di
B-1)". Acceso, i comandi usano il percorso di prima (passo provvisorio
nel progetto). Vale fino alla chiusura del programma (non si salva). È
scritto nel rapporto di diagnostica ("Anteprima classica: true/false").
La rimozione si valuta alla fine della fase B.

## 3. Test

| Test | Che cosa verifica | Piano |
|---|---|---|
| `a_preview_is_shown_and_nowhere_else_until_it_is_kept` (`creabim-core`) | anteprima mostrata, buttata, tenuta (un passo, il progetto è ciò che era mostrato, Annulla e Ripeti esatti); ogni modifica confermata la chiude; il progetto smontato per il salvataggio è quello confermato | R6, E2 |
| `r6_the_project_does_not_change_before_the_click_that_confirms` | Sposta, Ruota, Scala, Specchia, Offset: in ogni fase e in 12 fotogrammi di inseguimento il progetto confermato, la sua revisione e la cronologia non cambiano; una copia salvata in quel momento è il progetto di prima; al clic un passo e il progetto è esattamente ciò che era mostrato | R6, E2 |
| `r6_copies_following_the_pointer_are_not_in_the_project` | copie con Ctrl: nessuna nel progetto prima del suo clic, un passo ciascuna, Esc lascia quelle posate | R6 |
| `r6_a_grip_drag_changes_the_project_at_the_release` | maniglia di un muro in pianta: progetto invariato durante il trascinamento, un passo al rilascio, uguale a ciò che era mostrato; Annulla e Ripeti esatti | R6, E2 |
| test di equivalenza di B-0 (modulo `equivalenza`) | ora sul percorso nuovo: il disegno mostrato è la pianta intera del modello mostrato; il progetto confermato disegna esattamente ciò che era mostrato | E1, E2 |
| R1, R2, E1 con l'anteprima classica (`…_classic_preview`, `what_the_classic_preview_shows_is_what_it_confirms`, `the_classic_preview_is_a_step_while_following`) | il percorso di prima funziona ancora e dà gli stessi risultati | D5 |
| `a_live_edit_taken_back_meanwhile_touches_no_step`, `a_live_edit_preview_asked_the_same_again_is_kept_only_if_nothing_else_changed`, `copies_left_behind_stay_when_the_next_copies_are_taken_back` (`modal.rs`) | V-01 e P-3 sul percorso nuovo | R1, R2 |
| `a_preview_no_command_shows_is_taken_back` | un'anteprima che nessun comando mostra più viene tolta; quella di un comando resta | R6 |
| tutti i test esistenti | passano | R4, R7 |

**Test cambiati di proposito** (dichiarato): tre test di `modal.rs`
(`a_live_edit_never_discards_a_step_with_its_name_that_it_did_not_make`,
`a_live_edit_asked_the_same_again_keeps_it_only_if_nothing_else_changed`,
`copies_left_behind_stay_when_the_next_copies_are_cancelled`) descrivono
l'anteprima come passo di annullamento: restano **identici** ma girano
con l'anteprima classica accesa; per ognuno c'è il corrispondente sul
percorso nuovo (tabella sopra). `CopyPreview::keep` ora riceve il
documento.

**Guasti intenzionali verificati:** tolta la conferma al clic
(`Modal::step`), `r6_the_project_does_not_change_before_the_click_that_confirms`
fallisce; tolta la conferma al rilascio della maniglia,
`r6_a_grip_drag_changes_the_project_at_the_release` fallisce.

**Trovato e corretto durante il lavoro:** dopo il primo passaggio, a
mouse fermo durante un comando il programma ridisegnava di continuo
(confronto tra la revisione mostrata e quella confermata). I test di
P-3 (`still_preview`) lo hanno intercettato; corretto prima del commit.

## 4. Misure

Profilo `fast`, contenitore a 4 core virtuali; prima e dopo **nello
stesso programma**, alternando l'interruttore (prima = anteprima
classica). OSNAP acceso. Mediana del tempo per fotogramma durante il
comando.

| Scenario | Elementi | Prima (classica) | Dopo (B-1) |
|---|---|---|---|
| BIM 8 copie: 1 muro | 1.680 | 492 ms | 504 ms |
| BIM 8 copie: 1 linea | 1.681 | 471 ms | 474 ms |
| Specchia 1 muro (casa) | 646 | 26,2 ms | 24,7 ms |
| Offset 1 muro (casa) | 646 | 26,8 ms | 24,8 ms |
| BIM 8 copie: 1 muro, con snap della vista 3D | 1.680 | 882 ms | 932 ms |
| BIM 8 copie: 1 linea, con snap della vista 3D | 1.681 | 844 ms | 861 ms |
| Specchia 1 muro (casa), con snap 3D | 646 | 92,8 ms | 89,6 ms |
| Offset 1 muro (casa), con snap 3D | 646 | 93,1 ms | 90,6 ms |
| Sposta 1 linea su 10.000 | 10.640 | 112 ms | 123 ms |

Costo di un cambiamento dell'anteprima (40 cambiamenti, mediana):

| Progetto | Prima (passo nel progetto) | Dopo (copia del progetto) |
|---|---|---|
| casa + 10.000 linee, 1 linea | 0,03 ms | 2,25 ms |
| BIM 8 copie, 1 muro | 0,93 ms | 2,61 ms |
| BIM 24 copie, 1 muro | 2,92 ms | 4,79 ms |

Il criterio del piano (copia sotto i 28 ms con 10.000 elementi) è
rispettato: 2,25 ms. Per velocità B-1 è **neutro**, come previsto: le
differenze per fotogramma sono dentro la variazione tra ripetizioni,
tranne "1 linea su 10.000" (+11 ms, di cui 2,2 ms di copia; il resto non
spiegato, da ricontrollare nel collaudo). Il beneficio di B-1 è
d'integrità (requisito "nessuna modifica prima della conferma"); i
guadagni di velocità vengono dalle fasi B-2…B-5.

## 5. Ripristino indipendente

B-1 è un commit a sé: annullarlo riporta il percorso di prima senza
toccare DF-1, DF-3 e B-0. Senza annullarlo, l'interruttore "anteprima
classica" rimette il comportamento di prima durante la sessione.

## 6. Collaudo da fare sul PC dell'utente

- Sposta, Ruota, Scala, Specchia, Offset, copie con Ctrl, maniglie in
  pianta e **in 3D**, spingi/tira: il disegno segue il cursore come
  prima; clic, Invio, Esc, Ctrl+Z come prima.
- Durante un comando, portare il cursore sulla vista 3D e tornare.
- Salva durante un comando: rifiutato con il messaggio (DF-3).
- Se qualcosa non va: accendere "Anteprima classica" nel pannello di
  diagnostica, ripetere, e dire se la differenza sparisce.

## 7. Esito del collaudo (5 dicembre 2026)

L'utente: "Collaudo B-1 sul mio PC completato con esito positivo. Tutte
le dieci verifiche sono state superate senza problemi riscontrati."

L'anteprima permanente `volumen-anteprima-20261205-1519-e41ce8e`
(commit e41ce8e) è il **punto di riferimento verificato dall'utente**
per i confronti delle fasi successive: va conservata.

Resta da ricontrollare, senza aprire un nuovo fronte di ottimizzazione,
lo scostamento di "Sposta 1 linea su 10.000" (112 → 123 ms): lo fa la
fase B-S. Esito in [p7-bs-risultati.md](p7-bs-risultati.md), sezione 4:
sul totale dentro la variazione fra giri; un costo piccolo e costante
di circa 9 ms per fotogramma in questo caso (copia del progetto e vista
2D), registrato senza intervenire.
