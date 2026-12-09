# Volumen 1.0.0 stabile

**Stato:** pubblicazione autorizzata il 9/12/2026. In corso, a mano dall'utente: vedi [guida-pubblicazione.md](guida-pubblicazione.md).

| | |
|---|---|
| Commit di riferimento | `9ee032fd779823cefda88c0b1d3d2692add6a527` |
| Tag | `stabile-volumen-1.0.0` |
| Pacchetto | `Volumen-windows-x64.zip`, 25.735.744 byte, lo stesso file della copia permanente `volumen-anteprima-20261207-1707-9ee032f` |
| SHA-256 zip | `8b1814a024cc0e28cb4e85d731e05ffc5ee1ee5223cc68467a9490b46f9b470c` |
| SHA-256 `Volumen.exe` | `6184b938bfe8642d97ca0f83e9a973360c8dda490afd7b0912861fb505d98aa7` |
| SHA-256 `volumen-cli.exe` | `822dabb73520c7ec8e7bdfed1d0d8c50e252f926da8ee363c6bd02d9d931cee3` |

File di questa cartella:
- [note-release.md](note-release.md): descrizione della release, cioè collaudi, limiti, configurazioni non verificate e ripristino;
- [SHA256SUMS.txt](SHA256SUMS.txt): impronta dello zip, allegata alla release;
- [guida-pubblicazione.md](guida-pubblicazione.md): i passi sul sito di GitHub.

## Verifiche prima della pubblicazione (9/12, fatte da Claude)

- **Codice:** nessuna modifica al programma dopo 9ee032f. `git diff 9ee032f` su `crates/` e `.github/` è vuoto; i commit successivi toccano solo `docs/`.
- **DXF:** nessun intervento iniziato né fatto. Il problema di scala dipendeva dalle unità del file di origine, in pollici invece che in millimetri (indicazione dell'utente).
- **Pacchetto:**
  - lo zip, scaricato dalla copia permanente, ha la dimensione e l'impronta indicate sopra, uguali al `SHA256SUMS.txt` della copia;
  - `Volumen.exe` e `volumen-cli.exe`, estratti, hanno le impronte indicate.
- **Nome del tag:** libero prima della pubblicazione. Non comincia con "v", quindi non avvia `release.yml`, che ricompilerebbe.
- **Release esistenti:** 59, tutte anteprime `volumen-anteprima…`. Elenco salvato per il confronto dopo la pubblicazione.
- **Automatismi:** `publish-preview.sh` crea e modifica solo `volumen-anteprima` e le sue copie datate; non tocca altre release.
