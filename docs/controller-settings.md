# Controller Settings — Settaggi Ottimali

> Registro ufficiale dei settaggi ottimali per **GPL (Grand Prix Legends)** su **Windows 11**.
> Gestito dall'agente `controller-compatibility`. Fonti: PCGamingWiki GPL/GP4 Input,
> Windows 11 Controller Setup 2026, Controller Compatibility on PC (DS4Windows/x360ce/HidHide),
> SRMZ/GPLWorld/Overtake.gg, Logitech/Thrustmaster/Fanatec docs. Ultimo aggiornamento: 2026-08-26.
> Ogni modifica a `player.ini` / `core.ini` deve seguire la policy in `docs/ini-schemas/`.

## TL;DR — Quale configurazione scegliere?

| Controller | Connessione consigliata GPL | Latenza tipica | Middleware GPL | Asse gas/freno | FFB |
|---|---|---|---|---|---|
| **Xbox Series X\|S** | USB cablata (o Adapter 2.4 GHz) | 4–8 ms USB, 12–20 ms BT | Nessuno | Left Stick Y (evita trigger Z) | No |
| **PS5 DualSense** | USB-C cablata | 5–9 ms USB, 15–25 ms BT | Nessuno per GPL; DS4Windows solo se serve anche per giochi XInput | Left Stick Y | Rumble base |
| **Logitech G29/G923** | USB diretta motherboard | 5–8 ms | Nessuno | Pedali separati (Y+Ry) | Sì (dinput8) |
| **Thrustmaster T300/TX/T150** | USB + alimentatore | 4–7 ms | Nessuno | Separati OFF combined | Sì |
| **Fanatec CSL/DD** | USB + base alimentata | 3–6 ms | FanaLab opzionale | Separati | Sì |

> GPL è **DirectInput 7**. I pad moderni **funzionano nativamente** ma con quirks.
> Non servono tool per GPL standalone — DS4Windows/x360ce/HidHide servono solo
> quando lo stesso PC deve emulare XInput per giochi moderni o quando hai 3+ USB.

---

## 1. Principi GPL — validi per tutti i controller

### 1.1 DirectInput, joy.cpl, e limite 2 dispositivi

- GPL vede solo **Controller A + Controller B**. `Win+R -> joy.cpl` mostra l'ordine.
  Se hai **3+ dispositivi** (volante + pedaliera standalone + shifter/H-pattern):
  usa `vJoy` (driver virtuale) + `Joystick Gremlin` (merge assi) + `HidHide`
  (nasconde i fisici, espone solo vJoy come Joystick 1/2). Trovato verificato su
  GPLWorld/SRMZ per Fanatec ClubSport V3 + Simucube OSW.
- **Riordino**: Pannello di controllo -> Hardware e suoni -> Dispositivi e stampanti
  -> click destro volante/pedali -> Impostazioni controller di gioco -> Avanzate
  -> Dispositivo preferito. Ordine ideale: **1) Volante, 2) Pedali, 3) Shifter**.
  GPL assegna `Axis 0` al primo — se ti assegna lo shifter come volante, l'ordine è sbagliato.
- **Calibrazione**: sempre fuori da GPL — `joy.cpl -> Proprietà -> Impostazioni ->
  Calibra` + pannello vendor. GPL non calibra.

### 1.2 Linearità, deadzone, app.ini

- **Slider GPL** (Opzioni -> Comandi -> Steering linearity): `Lineare` per volanti
  (1:1), ~65–75% verso **Non-lineare** per gamepad (addolcisce il centro).
- **Deadzone**: 2–5% in `joy.cpl`/G HUB/Control Panel, non in GPL. GPL non ha deadzone
  interno utile.
- **Rotazione**: auto 1967 = ~540° reali, ma GPL visualizza ~270° a schermo.
  Per giocabilità 360° è lo standard community (G29/G923). Vedi preset per volante.
- **Ordine dei test prima di correre**: `joy.cpl` deve mostrare centro = 0, fine corsa
  ±100% su ogni asse, ritorno al centro stabile. In GPL: Opzioni -> Comandi ->
  Imposta comandi -> gira a sinistra: deve comparire `Axis 0><` (non `0<>` invertito).

### 1.3 Combined pedals — la trappola #1

> Vendor panel con `Combined pedals / Report combined pedals` attivo = gas e freno
> sullo stesso asse Z (centro=entrambi rilasciati, su=gas, giù=freno). GPL vede un
> solo asse = non puoi dosare freno e gas insieme, trail-braking impossibile.

**Fix**: pannello vendor -> **disattiva Combined** -> gas = Y, freno = Z/Rz separati.
Se il pannello non ha toggle: `DXTweak2` (min/max a 0 sull'asse combinato) o merge
`vJoy+Gremlin`. Se la calibrazione in `joy.cpl` mostra gas e freno sullo stesso
indicatore, è combined.

---

## 2. Xbox Series X\|S Controller — preset GPL

### 2.1 Connessioni

| Metodo | Come | Pro | Contro |
|---|---|---|---|
| **USB** (consigliato) | Cavo USB-C dati (non solo ricarica) | Latenza minima, ricarica, nessuna interferenza | Cavo |
| **Xbox Wireless Adapter** | Dongle MS 2.4 GHz -> Pair button | Latenza quasi-USB, audio jack cuffie, fino a 8 pad | Serve dongle, driver da aggiornare |
| **Bluetooth** | Settings -> Bluetooth -> Pair (tieni premuto Pair sul pad) | Comodo | +8–15 ms jitter, rischio disconnessione se dongle Wi-Fi 2.4 vicino |

**Firmware**: Xbox Accessories app (Microsoft Store) -> aggiorna subito.
**BT risparmio energia**: Gestione dispositivi -> Radio Bluetooth -> togli
`Consenti al computer di spegnere il dispositivo`.

### 2.2 Layout consigliato (evita trigger combinati)

Motivo trigger: su DirectInput i due grilletti sono **asse Z combinato**
(sx = negativo, dx = positivo). GPL in Z vede gas contro freno.

```
Steering (asse sterzo) .... Right Stick X   (Axis 0>< = sinistra)
Throttle ................... Left Stick Y su (Axis 1, invertito in GPL se serve)
Brake ...................... Left Stick Y giù
Shift Up / Down ............ RB / LB (o A/B — scegli)
Look left/right ............ D-pad or LT/RT liberi
Pit / Reset ................ X / Y
Menu select ................ A / Menu
```

Alternativa se vuoi i trigger: usa `UCR (Universal Control Remapper)` -> Axis Split
Z in due assi virtuali -> mappa su vJoy, poi seleziona vJoy in GPL. Ma per Tol
lo stick-Y è più stabile.

### 2.3 Settaggi GPL per Xbox

- `player.ini [ Controls ]` -> `wheel=1`, deadzone implicita via `joy.cpl` 3%,
  linearity = **non-lineare ~70%** (barra 1/3 da destra).
- In GPL: Opzioni -> Comandi -> seleziona `Joypad` (non `Joystick` se disponibile
  — profilo con curva più morbida).
- Disattiva `Steam Input` per GPL (non è gioco Steam) — lascia DS4Windows spento
  (non serve per Xbox).
- **Fix scroll infinito menu**: se il menu scorre da solo, in Imposta comandi
  cancella binding su Z/Rz (trigger) -> lascia solo assi stick.

### 2.4 Checklist Xbox

- [ ] `joy.cpl` mostra `Xbox Controller`, assi <5% deadzone, trigger Z centrato
- [ ] GPL `Axis 0><` a sinistra, `Axis 1` su/giù per gas/freno
- [ ] Linearity 70% non-lineare, assists OFF (GPL Rank richiede `brake_help=0`)
- [ ] Test 5 giri a Monza — throttle e brake indipendenti al 100%

---

## 3. PS5 DualSense / DualShock 4 — preset GPL

### 3.1 Connessioni

| Metodo | Come | Pro | Contro |
|---|---|---|---|
| **USB-C** (consigliato) | Cavo dati USB-C | Latenza minima, haptics alimentate, batteria indicata | Cavo |
| **Bluetooth** | DualSense: `PS + Create` fino a doppio lampeggio; DS4: `PS+Share` | Wireless | Windows lo vede come `Wireless Controller` HID, polling 250 Hz con possibile jitter; audio può passare a profilo `Headset (HFP)` mono -> forza `Stereo` |

> GPL **vede** il DualSense via DirectInput senza tool (GPL non è XInput-only!).
> DS4Windows serve solo se sullo stesso PC giochi anche a titoli XInput-only
> (Game Pass/Epic) e vuoi un unico profilo Xbox-emulato — mai insieme a Steam Input
> senza HidHide (doppi input).

### 3.2 Layout speculare a Xbox (consigliato identical)

```
Steering ................... Right Stick X
Throttle/Brake ............. Left Stick Y (su/giù)
Shift ...................... L1 / R1
Look ....................... L2/R2 (grilletti ora liberi) + D-pad
Pit / Reset ................ Cross / Circle
```

Se preferisci grilletti: stesso problema Z combinato di Xbox — solo UCR/vJoy li splitta.
Haptics/adaptive: GPL non le usa (1998) — vibrazione base FFB funziona via
DirectInput rumble motors (standard), non adaptive.

### 3.3 Settaggi GPL per PS5

- Identici a Xbox: `Joypad` profilo, non-lineare 70%, deadzone 3–5% in Windows.
- **Audio BT fix**: Impostazioni -> Sistema -> Audio -> Output: disattiva
  `Headset - Wireless Controller (Hands-free)` se appare, lascia `Headphones (Stereo)`.
- **DS4Windows (opzionale outside-GPL)**: installa `ViGEmBus` + `DsHidMini`,
  crea profilo Xbox 360 emulated, in HidHide nascondi `Wireless Controller` fisico
  -> esponi solo virtuale. Per GPL: **disattiva** il profilo / chiudi DS4Windows
  e lascia passare il `Wireless Controller` diretto.

### 3.4 Checklist PS5

- [ ] `joy.cpl` mostra `Wireless Controller`, assi puliti, nessun drift
- [ ] Stessa verifica `Axis 0><` e STick-Y
- [ ] Bottone PS non mapeato in GPL (riservato a overlay)
- [ ] Audio output = Stereo, non HFP

---

## 4. Volanti — preset per modello

### 4.1 Logitech G29 / G923 / G920 / G27

```
G HUB:
  Operating Range .......... 360° (GPL)  [900° solo per mod realistici 540]
  Sensitivity .............. 50 (default)
  Centering Spring ........ OFF (deve gestire GPL)
  Damper / Spring .......... 0
  Force Feedback ........... 85%
  Allow game to adjust ..... ON

Windows joy.cpl:
  Combined pedals .......... OFF  (Y = gas, Z = freno, o Rz per G923)
  Calibra pedali ........... premi a fondo ogni pedale una volta dopo avvio

GPL:
  Profilo .................. Wheel
  Linearity ................ Linear (0%)
  FFB Strength ............. 65–80% (evita clipping su cordoli Monza)
  Wheel lock ............... ~18–22° in GPL (dipende da 360° / steering ratio)
  Deadzone ................. 0 in GPL (già in G HUB 2%)
```

Note: **rubber brake mod / progressive spring G923**: GPL frenata richiede 70–80%
prima del blocco. Non servono sw per clutch — GPL 1967 ha H-pattern opzionale (auto-clutch ok).

### 4.2 Thrustmaster T300 / T500 / TX / T150 / T-GT

```
Control Panel:
  Rotation ................. 360°–540° (consigliato 540 per T300)
  FFB ...................... 75% master, 100% in game -> poi abbassa se clipping
  Auto-center .............. By game
  Combined pedals .......... OFF (uncheck) — se non c'è toggle, usa DXTweak2
  Boost / Enhanced Mode .... OFF per GPL (polling standard 250 Hz stabile)

GPL:
  Linearity ................ Linear
  FFB ...................... 60–75%
  Damper ................... 20% (Thrustmaster driver 2024+ ha damper naturale)
```

Nota clutch: con `Combined OFF` la frizione appare su 3° asse — GPL ne ignora uno.
Se hai T3PA 3 pedali e vuoi frizione: `vJoy` merge o `Thrustmaster Combined Y Axis`
temporaneo (ma perdi separazione) — consigliato lasciare frizione non usata o
auto-clutch ON in `player.ini [ Options ] auto_shift` per iniziare.

### 4.3 Fanatec CSL / ClubSport / DD (Direct Drive)

```
Fanatec Driver / Tuning Menu (volante):
  SEN ...................... 360
  FF ....................... 60
  SHO ...................... 100
  ABS ...................... 75 (vibrazione pedale freno se CSL Loadcell)
  DRI ...................... -02  (drift, -2 per GPL vecchio FFB)
  FOR/SPR/DPR .............. 100 / 100 / 50
  Deadzone ................. 0

GPL:
  Linearity Linear, FFB 55–65% (DD molto forte — evita taglio dita)
  Se hai pedali V3 + base + shifter (3 USB): vJoy+Gremlin+HidHide obbligatorio
```

### 4.4 Moza / Simucube / Simagic (Direct Drive moderni)

Stessa filosofia: 360° SEN, FFB basso in GPL, deadzone 0. Verifica `joy.cpl`
mostri un solo device composto; se multipli, mergia con vJoy. Per Rank/valutazione
GPL: disattiva filtri driver esotici (inertia, friction) — GPL modella già tutto.

---

## 5. Bluetooth ottimizzato su Windows 11 (per tutti i pad)

1. **Hardware**: BT 5.0+ integrato o dongle esterno su porta USB frontale,
   distanza <2 m, evita Wi-Fi 2.4 GHz affollato sullo stesso canale.
2. **Driver**: Windows Update -> Driver opzionali -> installa BT + Xbox/PlayStation
   accessory updates. Riavvia dopo firmware pad.
3. **Alimentazione**: Gestione dispositivi -> Bluetooth / Controller -> Proprietà ->
   Risparmio energia -> disattiva `Consenti al computer di spegnere`.
4. **Prestazioni**: per gare a tempo/ranked, **preferisci USB o Adapter**.
   Lab 2025/26: USB 4–9 ms, Adapter 6–10 ms, BT 12–25 ms con jitter.
5. **Test obbligatorio prima di Hotlap**: `joy.cpl -> Proprietà` deve mostrare
   centro stabile, ogni asse a 0 al rilascio, ±100% a fine corsa. In GPL
   `Imposta comandi` nessun asse deve tremare da solo.

---

## 6. INI — cosa tocca Pitlane

| File | Sezione | Chiavi toccate da Pitlane (e solo quelle) |
|---|---|---|
| `players/<Name>/player.ini` | `[ Controls ]` | `wheel`, `pedals`, `shifter`, `steeringLinearity`, `forceFeedbackStrength` (se volante) |
| `core.ini` | `[ Joystick ]` `[ ForceFeedback ]` | `deadzone`, `allowDirectInput`, `ffbDevice`, `ffbStrength` |
| `app.ini` | `[ Input ]` | cache binding — solo se `gpl -setup` non già scritto |

> Pitlane non sovrascrive mai binding utente senza backup:
> `repository/controllers/<epoch>/player.ini.bak` + entry in `gpl-pitlane.toml`
> `[controllers]` (vedi `crates/gpl-pitlane-core/src/controller/`).

---

## 7. Decision tree — quale tool serve davvero?

```
GPL standalone su Windows 11?
├─ Solo GPL + volante/pad via USB/BT
│  └─ Nessun middleware. Configura in joy.cpl + GPL Controls.
├─ Stesso PC deve giocare anche a titoli XInput-only (Game Pass/Epic) con DualSense
│  └─ DS4Windows + ViGEmBus + HidHide (chiudi per GPL o lascia HID diretto)
├─ Pad economico DirectInput no-XInput (budget/8BitDo/BT clone)
│  └─ x360ce nella cartella exe DEL GIOCO (non di sistema), 32/64 bit = exe
├─ 3+ USB (wheel + pedals + shifter/handbrake) -> GPL vede solo 2
│  └─ vJoy + Joystick Gremlin + HidHide (nascondi fisici, esponi vJoy)
└─ Trigger Z combinati (gas vs freno) su pad
   └─ UCR Axis Split o layout Stick-Y (consigliato)
```

**Mai** DS4Windows + Steam Input insieme senza HidHide (doppio input).
**Mai** x360ce in `System32` — solo nella cartella dell'eseguibile.

---

## 8. Fonti e verifiche

- PCGamingWiki — Grand Prix Legends & Grand Prix 4 tabelle Input (2026)
- Windows 11 Controller Setup (Mar 2026) — Xbox Adapter vs BT latency, DualSense USB
- Controller Compatibility on PC (May 2026) — XInput/DirectInput, DS4Windows / x360ce / HidHide / UCR
- gplworld.de Easy Install + GPL Structure docs, SRMZ GPL on Linux FAQ — combined pedals, DXTweak2, device order
- Overtake.gg GP4/GPL wheel threads — T300/G29 separate-axis fix, vJoy+Gremlin+ HidHide 3-controller solve
- Logitech G HUB / Thrustmaster Control Panel / Fanatec Driver docs — calibration, 360° raccomandato GPL

> Per contributi: aggiorna questo file e `docs/ini-schemas/player.ini.md`;
> `controller-compatibility` agent valida prima di merge. Esegui
> `cargo test --workspace` e `cargo clippy --workspace -- -D warnings`.
