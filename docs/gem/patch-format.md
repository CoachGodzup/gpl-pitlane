# Formato delle patch XML di GEM+ (verificato su gpl67, 2026-12-28)

| Elemento | Significato |
|---|---|
| `ExeSection` | sezione PE richiesta: `Name`, `MinimumFileSize`, `MinimumVirtualSize` |
| `BinaryPatch` | scrive `Data` (hex) a `VirtualAddress` |
| `Relocation` | scrive a `FromVirtualAddress` il riferimento a `ToVirtualAddress` |
| `ResourceString` | sostituisce la stringa di risorsa `Id` con `Value` |

Tipi di `Relocation` (numerazione COFF i386), senza sommare il valore già presente:
- `0x0006` DIR32: `To` (2184 usi)
- `0x0014` REL32: `To - (From + 4)` (819 usi)

## Verifica

`gpl.exe` 1.08 + i 21 XML in ordine numerico, confrontato in memoria con `gplc67.exe`:
- fuori da `.rsrc` restano **21 byte diversi**, in `0x531A30-0x531A62`, `0x539480`, `0x54CC1C`: da spiegare;
- dentro `.rsrc` circa 14.800 byte: le stringhe di risorsa non sono simulate dallo script.

Non sono stati confrontati gli header PE. Lo script `verify_gpl67.py` è una prova esplorativa:
va eseguito da `docs/` con Python e `pefile`, e richiede i file in `binaries/extracted-1.08/`.

gplvr afferma che GPLPatchDLL somma 8 agli indirizzi in `[0x54C5B8, 0x971FFF]`. Per questi XML
non risulta: senza lo spostamento i byte diversi sono 21, con lo spostamento 1069.
