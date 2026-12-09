# Volumen 1.0.0 stabile: guida alla pubblicazione manuale

Pubblicazione autorizzata dall'utente il 9 dicembre 2026. Scelta: **a mano, sul sito di GitHub**, senza toccare codice, CI o automatismi. Questa sessione di Claude non può creare tag né release: il suo collegamento a GitHub lo vieta. Prima della pubblicazione, Claude ha verificato il pacchetto: vedi [README.md](README.md).

Tempo previsto: circa 15 minuti. Bisogna essere collegati a GitHub con l'account proprietario del repository.

> I nomi dei pulsanti sono quelli dell'interfaccia inglese di GitHub. Se qualcosa non corrisponde, fermarsi e chiedere: non improvvisare.

---

## Passo 1: scaricare il pacchetto collaudato

1. Aprire la copia permanente dell'anteprima collaudata:
   https://github.com/orobicalegno/CreaBIM/releases/tag/volumen-anteprima-20261207-1707-9ee032f
2. In **Assets**, cliccare **`Volumen-windows-x64.zip`** e salvarlo, per esempio nella cartella Download. Il file pesa 25.735.744 byte (circa 24,5 MB).
   - Non usare il file dell'anteprima "volumen-anteprima" senza data: quella cambia a ogni modifica.
   - Non estrarre lo zip e non rinominarlo.
3. Scaricare anche il file delle impronte. Aprire
   https://github.com/orobicalegno/CreaBIM/blob/volumen-round2/docs/stabile-1.0.0/SHA256SUMS.txt
   e cliccare il pulsante **Download raw file** (freccia verso il basso, in alto a destra del contenuto). Il file deve chiamarsi esattamente `SHA256SUMS.txt`.
4. Controllare l'impronta. Aprire PowerShell (Start → scrivere `PowerShell` → Invio) e scrivere:

   ```
   Get-FileHash "$env:USERPROFILE\Downloads\Volumen-windows-x64.zip"
   ```

   Nella colonna **Hash** deve comparire:

   ```
   8B1814A024CC0E28CB4E85D731E05FFC5EE1EE5223CC68467A9490B46F9B470C
   ```

   Se è diversa, **fermarsi** e avvisare Claude.

## Passo 2: preparare il commit esatto 9ee032f

Il modulo della release di GitHub non permette di scegliere un commit qualsiasi, ma solo un ramo. Si crea quindi un ramo d'appoggio che parte esattamente da 9ee032f:

1. Aprire:
   https://github.com/orobicalegno/CreaBIM/tree/9ee032fd779823cefda88c0b1d3d2692add6a527
   In alto a sinistra, sopra l'elenco dei file, il selettore mostra **`9ee032f`**.
2. Cliccare quel selettore e, nella casella, scrivere:

   ```
   base-stabile-1.0.0
   ```

3. Cliccare **Create branch base-stabile-1.0.0 from 9ee032f**. Controllare che la voce dica proprio "from 9ee032f".

Questo ramo non avvia la CI, che parte solo su `main` e sulle PR. Dopo la verifica del passo 5 si può cancellare.

## Passo 3: creare il tag e la release

1. Aprire:
   https://github.com/orobicalegno/CreaBIM/releases/new
2. **Tag** (selettore "Choose a tag" / "Select tag"): scrivere

   ```
   stabile-volumen-1.0.0
   ```

   poi cliccare **Create new tag: stabile-volumen-1.0.0 on publish**.
   - Il nome deve essere esatto, tutto minuscolo.
   - Non deve cominciare con "v": un tag che comincia con "v" ricompilerebbe il programma.
3. **Target**: scegliere il ramo **`base-stabile-1.0.0`**, non `main` né `volumen-round2`.
4. **Release title**:

   ```
   Volumen 1.0.0 (stabile)
   ```

5. **Descrizione**:
   1. Aprire https://github.com/orobicalegno/CreaBIM/blob/volumen-round2/docs/stabile-1.0.0/note-release.md
   2. Cliccare **Copy raw file** (icona dei due fogli, in alto a destra).
   3. Incollare nella casella della descrizione.
   4. Con **Preview** si può controllare l'aspetto.
6. **Allegati**: trascinare nella zona "Attach binaries" i due file del passo 1, `Volumen-windows-x64.zip` e `SHA256SUMS.txt`. Aspettare che entrambi siano caricati: la barra di avanzamento sparisce e compare il nome.
7. In fondo alla pagina:
   - **Set as a pre-release**: **NON** spuntato;
   - **Set as the latest release**: spuntato.
8. Cliccare **Publish release**.

## Passo 4: proteggere il tag

1. Aprire:
   https://github.com/orobicalegno/CreaBIM/settings/rules
   (oppure Settings → nel menu a sinistra **Rules** → **Rulesets**).
2. **New ruleset** → **New tag ruleset**.
3. Compilare:
   - **Ruleset Name**: `Versioni stabili protette`;
   - **Enforcement status**: **Active**;
   - **Bypass list**: lasciare **vuota**;
   - **Target tags** → **Add target** → **Include by pattern** → scrivere `stabile-*` → **Add Inclusion pattern**;
   - **Rules**: spuntare **Restrict updates**, **Restrict deletions** e **Block force pushes**;
   - lasciare **non** spuntato **Restrict creations**: servirà per creare le stabili future (per esempio `stabile-volumen-1.0.1`).
4. Cliccare **Create**.

Effetto: nessuno, compresi gli amministratori e gli automatismi, può spostare o cancellare i tag `stabile-*` finché la regola è attiva. Le anteprime (`volumen-anteprima…`) non sono toccate da questa regola.

### Perché non si attivano le "release immutabili"

GitHub offre anche un interruttore che rende le release non modificabili. Vale però per **tutto** il repository.

Il sistema delle anteprime, a ogni PR:
- sostituisce i file della release `volumen-anteprima`;
- sposta il suo tag.

Con l'interruttore acceso smetterebbe di funzionare, e cambiarlo vorrebbe dire modificare gli automatismi: escluso per questa versione. La release stabile resta comunque protetta:
- **nessun automatismo la tocca**:
  - lo script delle anteprime agisce solo sulle release `volumen-anteprima…` (verificato nel codice);
  - il flusso di rilascio di CreaBIM parte solo con tag che cominciano con "v";
- può cancellarla solo un amministratore, a mano, con conferma;
- il tag è protetto (passo 4), il file identico resta nella copia permanente dell'anteprima e l'impronta è registrata qui. Una release cancellata per sbaglio si può quindi ricreare identica e verificabile.

## Passo 5: avvisare Claude

Scrivere "pubblicata". Claude verifica, solo leggendo:
- che il tag `stabile-volumen-1.0.0` punti a 9ee032fd779823cefda88c0b1d3d2692add6a527;
- che la release non sia un'anteprima e abbia i due file;
- che lo zip scaricato dalla release abbia l'impronta `8b1814a0…b470c` e che i due programmi contenuti abbiano le impronte giuste;
- che la regola di protezione sia attiva sui tag `stabile-*`;
- che le 59 release precedenti ci siano ancora tutte.

Dopo l'esito positivo, il ramo d'appoggio si può cancellare:
1. https://github.com/orobicalegno/CreaBIM/branches
2. cercare `base-stabile-1.0.0`;
3. cliccare l'icona del cestino.

Il tag resta: punta al commit, non al ramo.
