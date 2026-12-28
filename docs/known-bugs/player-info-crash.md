# Crash aprendo la schermata del giocatore (Player Info)

- **Segnalato da:** Matteo, 2026-12-28. Non ancora riprodotto qui.
- **Ambiente:** GPL installato con GPLPS, avviato con GEM+.
- **Passi:** avviare il gioco, aprire l'interfaccia del giocatore.
- **Risultato:** crash; bisogna riavviare (da chiarire: il gioco o il PC).

## Indizi (nessuno è una causa confermata)

1. Il blog GPLPS avverte che con i rasterizer V2, predefiniti nelle versioni recenti, il cursore
   non si vede nei campi di testo della schermata "driver information". Stessa schermata, sintomo diverso.
2. [Tally-Ho Corner](https://tallyhocorner.com/2023/10/getting-started-with-grand-prix-legends/)
   consiglia di creare il giocatore con `gpl.exe`, uscire, e solo dopo aprire GEM+.
   Suggerisce anche di cambiare rasterizer in caso di crash all'avvio.

3. Pribluda 1.1.2.1 supporta `rastogl`, `rd3d7v2` e **una sola** versione di `roglv2.dll`
   (561152 byte, 22/02/2008); `rastd3d7` non è supportato. Con `rastd3d7` usare la 1.1.1.0 o disattivarlo.

## Da provare, una variabile alla volta

- `gpl.exe` diretto contro exe generato da GEM+
- `lastRasterizerDLL`: `roglv2.dll`, `rd3d7v2.dll`, `rastd3d7.dll`
- Pribluda attivo / disattivo
- giocatore nuovo contro esistente

## Dati da raccogliere

Versione di Windows, GPU, versione dell'installer, mod, `app.ini`, `core.ini`, `player.ini`,
codice di eccezione e modulo dal Visualizzatore eventi, `GPLPatchLog.txt`, dump del crash.

## Requisito per la riscrittura

Test di regressione: aprire Player Info, modificare un campo, uscire, per ogni rasterizer supportato.
