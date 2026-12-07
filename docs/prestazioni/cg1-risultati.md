# CG-1: linee di giunzione residue in White Model e Maquette

Correzione autorizzata dall'utente il 7 dicembre 2026, dopo il collaudo
positivo di P-6, come **unico** intervento prima del consolidamento della
versione stabile. Fatta il 7 dicembre 2026 (commit cb3b192, anteprima
`volumen-anteprima-20261207-1707-9ee032f`). **Collaudata con esito
positivo** il 7 dicembre 2026 sul PC dell'utente: tutte le nove
verifiche del §7 superate, linee di giunzione residue scomparse.

## 1. Il difetto riprodotto

Casa d'esempio, vista 3D, White Model, interruttore "giunzioni" spento
(gli stili "modello" nascondono le giunzioni tra facce complanari dello
stesso materiale). Disegnata con la scheda grafica software di questo
ambiente (lavapipe, Vulkan), in tre inquadrature, in White Model e in
Maquette, con le giunzioni spente e accese.

Si vedono, come nell'immagine dell'utente:
- sul timpano Ovest, due tratti della linea di solaio tra piano terra e
  primo piano (uno di 1,2 m tra le finestre, uno di circa 0,7 m vicino
  allo spigolo, 30 cm più in basso);
- sulle facciate Nord e Sud, tratti lunghi della stessa linea;
- piccoli tratti verticali sui bordi di alcune finestre.

Con le giunzioni accese si vede tutta la linea (comportamento giusto).

Immagini prima/dopo in [prove/cg1/](prove/cg1/):
- `cg1-white-ovest-prima-dopo.png`: ingrandimento del timpano Ovest;
- `cg1-white-vista1-prima-dopo.png`, `cg1-white-vista2-prima-dopo.png`,
  `cg1-maquette-vista1-prima-dopo.png`: viste intere;
- `cg1-white-vista1-differenze.png`, `cg1-white-vista2-differenze.png`:
  in rosso i punti dell'immagine cambiati;
- `cg1-software-white-giardino-differenze.png`: il renderer software
  (viste 3D salvate, fogli, PDF), in rosso le linee tolte.

## 2. Le cause

Per ogni spigolo si è guardato quale elemento lo disegna e perché non
era riconosciuto come giunzione (sonde temporanee, non conservate: ogni
spigolo diviso in 40 tratti, ogni tratto provato a parte; ricerca degli
spigoli che cadono sui tratti dell'immagine).

**Causa 1, la principale: il lato della faccia cercato a 10 mm dentro un
triangolo più sottile di 10 mm.** La ricerca delle giunzioni
(`crates/creabim-geom/src/flush.rs`, `is_joint`) prende il triangolo
della faccia che contiene lo spigolo e, per sapere da che parte sta la
faccia, prova un punto 10 mm all'interno. Le giunzioni tra muro e
solaio dividono l'intonaco in strisce sottili: lungo la linea di solaio
c'è spesso un triangolo alto 15 mm a un'estremità e 0 all'altra. Dove è
più sottile di 10 mm il punto cade fuori, il programma crede che la
faccia stia dall'altra parte, cerca la continuazione dentro la faccia
stessa e conclude "non è una giunzione": lo spigolo si disegna tutto.
Per questo i tratti residui erano spesso un terzo esatto dello spigolo
(13 tratti su 40). È un problema di **suddivisione delle facce** unita a
una **tolleranza fissa** (10 mm).
Esempi: muro GF North, spigolo a quota 3,00 tra x 8,0 e 9,8; muro GF
West, spigolo a quota 3,00 tra y 2,2 e 3,4 (il tratto lungo sul timpano
Ovest); la striscia di 4 mm di intonaco accanto alle finestre del primo
piano (FF West).

**Causa 2: cuciture interne di una stessa faccia.** La faccia esterna
del muro GF West è divisa in pezzi che non si incontrano vertice con
vertice (un pezzo sotto quota 2,70, due sopra, con il vertice di quelli
sopra a metà del lato di quello sotto). Il lato del pezzo sotto è usato
da un solo triangolo e il calcolo degli spigoli lo prende per un bordo:
una linea dentro una superficie continua dello stesso elemento (il
tratto corto vicino allo spigolo, a quota 2,70). Si vede anche con le
giunzioni accese.

Escluse per i tratti dell'immagine: normali diverse (le facce sono
complanari), materiali diversi (stessi colori e stessa superficie),
ombre (i tratti sono linee di spigolo disegnate, non bordi d'ombra: lo
mostra la ricerca degli spigoli che cadono sui tratti). Le
sovrapposizioni parziali esistono, ma in punti non visibili (§6).

## 3. La correzione

Solo nel modo di **decidere** se una linea si disegna; nessuna modifica
alla geometria BIM, agli elementi, ai materiali, alle proprietà o alle
relazioni. Un solo punto, `FlushIndex::is_joint`, usato da tutti i
percorsi: 3D su scheda grafica (scena intera e pezzi di B-4) e renderer
software (viste 3D salvate, fogli, PDF).

1. Il lato della faccia si decide dal suo terzo vertice (il triangolo
   sta tutto da quella parte), non da un punto di prova: vale per
   triangoli di qualunque spessore.
2. Una linea dentro una faccia dello stesso elemento non si disegna se
   la faccia continua nello stesso piano oltre la linea **e** nessun'altra
   faccia dell'elemento la incontra lì. Se una faccia dell'elemento la
   incontra (un bordo di apertura, una sporgenza), la linea è uno spigolo
   vero e resta.

Restano disegnati: gli spigoli veri, i cambi di materiale, le aperture,
le discontinuità geometriche, i bordi verso il vuoto, gli elementi
selezionati, e le giunzioni quando l'utente le accende.

Le regole valgono per ogni tipo di elemento (muri, solai, tetti,
pilastri, travi, scale, oggetti), perché non guardano il tipo.

## 4. Test e prove inverse

Test nuovi in `flush.rs`:
- `a_joint_along_a_face_thinner_than_the_probe_is_found`: muro con la
  faccia che finisce in una striscia di 15 mm che si assottiglia a zero
  lungo la giunzione; con un muro uguale sopra la giunzione si nasconde,
  con uno di altro materiale o senza muro sopra resta.
- `a_seam_inside_one_face_is_no_line_but_a_corner_on_it_is`: faccia
  divisa in pezzi che non si incontrano vertice con vertice: la cucitura
  non si disegna; con una sporgenza dell'elemento lungo la cucitura sì;
  il contorno del muro resta.

Il test esistente `a_wall_on_a_like_wall_has_no_joint_but_a_different_one_has`
non è cambiato e passa.

Prove inverse (codice sbagliato rimesso temporaneamente, poi tolto):
- vecchio controllo del lato (punto a 10 mm): fallisce il primo test;
- senza la regola delle cuciture: fallisce il secondo;
- cuciture senza il controllo delle facce che incontrano la linea:
  fallisce il secondo (la linea della sporgenza sparirebbe).

Equivalenza e non regressione:
- tutti i test del programma passano, compresi quelli di B-4 che
  confrontano bit per bit i pezzi calcolati durante un comando con la
  scena intera, con le giunzioni accese e spente, in tutti gli stili;
- con le giunzioni accese le immagini sono **identiche** prima e dopo
  (White Model e Maquette, tre inquadrature: 0 punti diversi);
- gli altri stili (Shaded e gli altri, che non nascondono le giunzioni)
  non passano da questo codice: prospetti, sezioni e viste 3D salvate in
  Shaded esportati prima e dopo hanno le stesse linee;
- nel renderer software, White Model e Maquette: solo linee tolte, nessuna
  aggiunta (vista "3D Garden view": 74 e 72 tratti tolti, quelli visibili
  sulle linee di solaio agli spigoli e accanto alla loggia; "3D Street
  view": 5 e 9). Le viste salvate della casa d'esempio sono in Shaded:
  per la prova sono state esportate da una copia con lo stile cambiato.

Linee tolte in più rispetto ai tratti dell'immagine, controllate una per
una sui casi visibili: la striscia di 4 mm accanto alle finestre del
primo piano perde la linea doppia verso l'intonaco (resta quella del
bordo della finestra, 4 mm più in là).

## 5. Prestazioni

Ricerca delle giunzioni su tutta la scena (il caso più pesante: la vista
3D rifatta intera), versione di prova ottimizzata, migliore di 5 prove,
stessa macchina, prima e dopo alternati:

| Progetto | Spigoli | Prima | Dopo (due serie) |
|---|---|---|---|
| Casa d'esempio | 43 860 | 106 ms | 113 / 132 ms |
| BIM 8 copie | 219 478 | 538 ms | 461 / 564 ms |
| BIM 24 copie | 570 718 | 1 227 ms | 1 174 / 1 263 ms |

Le differenze sono nel rumore della macchina (± 15% tra due serie dello
stesso codice). Durante i comandi (B-4) la ricerca riguarda solo i pezzi
vicini a ciò che cambia: stesso costo relativo. Gli spigoli nascosti
aumentano (casa: 3 014 → 3 504; BIM 24: 35 654 → 36 216): meno linee da
disegnare.

## 6. Che cosa non è stato verificato, e limiti

- Provato solo con la scheda grafica software (lavapipe) e con il
  renderer software; **non su una GPU vera**, né con DirectX 12 o
  OpenGL.
- Provato sulla casa d'esempio e sui progetti BIM 8/24 (che la ripetono);
  non sul progetto dell'utente da cui viene l'immagine.
- **Limite noto, non corretto:** la decisione è ancora per spigolo
  intero. Uno spigolo coperto solo in parte da una faccia uguale (due
  elementi che si sovrappongono per un tratto) si disegna tutto. Nella
  casa d'esempio questi casi sono dentro i muri o dietro altre facce
  (bordi del solaio dentro i muri, montanti del parapetto della scala),
  non visibili. Dividere gli spigoli in tratti costerebbe tempo a ogni
  ricostruzione: non fatto senza autorizzazione.
- **Non corretto:** con le giunzioni **accese**, e negli altri stili, le
  cuciture interne di una faccia (causa 2) restano visibili. La correzione
  vale dove le giunzioni sono nascoste, come chiesto.

## 7. Collaudo sul PC dell'utente

Con l'anteprima permanente di questa correzione:
1. Casa d'esempio, 3D, **White Model**, giunzioni spente: girare attorno
   alla casa; sulle quattro facciate la linea tra piano terra e primo
   piano non deve comparire, nemmeno a tratti.
2. Lo stesso in **Maquette**.
3. Stesse viste con le giunzioni **accese**: le linee tornano tutte.
4. Bordi di finestre e porte, spigoli dei muri, gronde, parapetti, cambi
   di materiale (tetto, legno della loggia): devono restare tutti.
5. Shaded e gli altri stili: nessuna differenza rispetto a prima.
6. Progetto grande (BIM 8 o 24): stessa prova; tempo di apertura della
   vista 3D e fluidità di orbita come prima.
7. Durante Sposta o una maniglia di un muro, in White Model con le
   giunzioni spente: le linee non compaiono e non lampeggiano.
8. Viste 3D salvate in White Model e fogli/PDF che le contengono: le
   linee di solaio non compaiono.
9. Se possibile, il progetto dell'immagine originale di CG-1.
