# Documentazione raccolta (2026-12-28)

Materiale per riscrivere in Rust ciò che oggi fanno GPLPS Installer + patch + GEM+.

## Cos'è davvero "GPLPS"

GPLPS = *Grand Prix Legends Preservation Society*. Il loro programma è un **installer**
(Inno Setup), non uno strato di compatibilità a runtime. La compatibilità è la somma di:

| Pezzo | Cosa fa | Dove |
|---|---|---|
| Patch Papyrus fino a 1.2.0.2 | include il CPU Speed Fix; GEM+ supporta solo questa versione | `gplps/`, `patches/` |
| Rasterizer (`rastd3d7`, `rd3d7v2`, `roglv2`) | DLL grafiche, scelte con `lastRasterizerDLL` in `app.ini` | `rasterizer/` |
| Carsound, Bandwidth Patch, Teamfix | modifiche binarie a `gpl.exe` | `patches/` |
| Pribluda | HUD, DLL caricata nel processo; accetta solo rasterizer noti | `pribluda/` |
| GEM+ 2.5.0.32 | gestisce i carset e genera un exe modificato per ogni mod | `gem/` |
| iGOR | client per le gare online | `igor/` |

## Integrazione con GEM+

- GEM+ (`GEMP2.exe`) è in Visual Basic 6; le patch passano da `GPLPatchDLL.dll`.
- Funzioni esportate dalla DLL: `OpenExe`, `OpenExeReadOnly`, `PatchWithXml`, `PatchWithData`,
  `ReadGPLData`, `Get/UpdateResourceString[A]`, `SaveExe`, `CloseExe`, `CloseExeWithoutSave`.
- Le patch sono XML `<GPLPatch>` con `<ExeSection>` e `<BinaryPatch>` (`VirtualAddress` + `Data` hex).
- Secondo gplvr la DLL non rileva le collisioni fra patch: vince l'ultima, senza avvisi.
  Una riscrittura dovrebbe segnalarle.
- `gem/patch-xml/gpl67/`: le 21 patch XML del carset 67 (dall'installer 1.08), 3071 `BinaryPatch`, circa 109 KB.
  Due coppie scrivono sugli stessi indirizzi: 10 e 90 (6914 byte), 21 e 60 (205 byte).
  Può essere voluto: l'ordine di applicazione va quindi preservato e verificato.
- `gplc67.exe` è l'exe risultante. Rispetto a `gpl.exe` ha 5 sezioni in più:
  `modshim`, `modtext`, `modrdata`, `moddata`, `modbss`.
  Coppia ideale per un test: applicare gli XML a `gpl.exe` e confrontare con `gplc67.exe`.

## Sicurezza: scelta di progetto

Gli installer 0.97 e 1.08 includono vecchi driver kernel Papyrus non firmati (1998-2001).
La riscrittura **non deve installarli**: temporizzazione e joystick vanno gestiti in user mode.
La ricerca non ha trovato CVE pubblicate per questi driver.

## Cartelle

- `gplps/` pagine del progetto, manuali `.chm`/PDF, INI; `readme-1.08/` contiene i readme di tutte le patch
- `gem/` sito, manuali `.chm`, readme
- `patches/`, `pribluda/`, `rasterizer/`, `igor/`, `guides/`
- `source-refs/` documentazione da progetti open source (sotto)
- `known-bugs/` bug da non riprodurre
- `binaries/` programmi da analizzare, **esclusi da git**; hash e URL in `binaries/MANIFEST.md`

## Codice utile su GitHub

| Repo | Commit visto | Licenza | Perché |
|---|---|---|---|
| [Casqade/gplvr](https://github.com/Casqade/gplvr) | `1c336c7` | **nessuna trovata**: solo consultazione | `docs/patch-table.md` (232 punti di patch con indirizzi e funzioni), hook, patch XML |
| [rodneyramsay/rd3d11](https://github.com/rodneyramsay/rd3d11) | `377248a` | GPL-3.0 | rasterizer DX11, API delle DLL, formato MIP; copia in `source-refs/rd3d11` |
| [christoph-frick/nidhoeggr](https://github.com/christoph-frick/nidhoeggr) | `e9f8756` | GPL-3.0 | server e protocollo iGOR; copia in `source-refs/nidhoeggr` |
| [CoachGodzup/gpl-pitlane](https://github.com/CoachGodzup/gpl-pitlane) | `3a3aa53` | MIT | installer Rust/Tauri: ISO, ordine delle patch, INI |

Le note di rd3d11 sono in parte generate automaticamente: da verificare sui binari.
Riusare codice GPL-3.0 vincola la licenza del nuovo progetto.

## Mancanze

- `gplrast_v2.5.rar` non si estrae con `unar`/`bsdtar`, ma le due DLL V2 sono state prese dall'installer 1.08.
- XML delle patch per i carset diversi da gpl67.
- `GPU205026.zip`: link morto (404).
- PCGamingWiki e gpladdons rispondono 403 ai download automatici.
- ISO del gioco: non scaricata; serve la propria copia.

## Diritti

Manuali, pagine e readme appartengono ai rispettivi autori. Prima di rendere pubblico
il repo, valutare se tenerli o sostituirli con i soli link.
