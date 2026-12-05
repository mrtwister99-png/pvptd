# Telefonní playtest

## TEST režim

- [ ] Názvy věží a panelů jsou na telefonu čitelné, včetně dlouhých názvů jednotek.
- [ ] Vyberu věž z nabídky a postavím ji na volné políčko.
- [ ] Vyberu postavenou věž a vylepším ji.
- [ ] Prodám věž a ověřím potvrzovací okno.
- [ ] Otevřu panel posílání a odešlu jednotku; ověřím, že se objeví na mé lajně.
- [ ] Zkontroluji zejména `Forward This to Two People` a `Attachment_FINAL_final.zip`.
- [ ] Režim je zřetelně označen jako `TEST` / sandbox; jeho neomezené prostředky nejsou dostupné ve `VS BOT`.
- [ ] Počet G je v horní liště velký a čitelný i na malém displeji.
- [ ] V nabídce věží svítí jen věže, na které mám gold (u Special i diamant); na ostatní nemám.
- [ ] Kliknutí na postavenou věž ukáže kruh jejího dosahu; po upgradu je kruh větší.
- [ ] Glitch Injector má animovaný glitch vzhled i střelu (ne obyčejný ctverecek) a střílí rychle jen na blízko.
- [ ] Dva Glitch Injectory v dosahu se zrychlí o 20 % a mírně jim naroste kruh dosahu.
- [ ] Načítání: 99 % střílí ledový rampouch, zasahuje plošně a zamrazí tolik cílů, kolik je jeho rank (R1 jeden, výš víc).

## VS BOT – dotykové akce a pauza

- [ ] Ve spuštěném kole ověřím, že jeden tap odešle právě jednu jednotku a odečte její cenu jednou.
- [ ] Posunutí seznamu jednotek neodešle žádnou jednotku.
- [ ] Zrušený dotyk (uvolnění mimo položku) neodešle jednotku ani neutratí gold.
- [ ] Po dobu herní pauzy se nehýbou creepi/střely, neběží souboj ani income; po návratu z pauzy pokračují zmražené časovače.
- [ ] Ve `VS BOT` není viditelné tlačítko `CHEAT`; začíná s běžnými prostředky a životy.

## Záznam zápasu VS BOT

První měření spusťte běžnou rychlostí. Nepoužívejte `GAME_SPEED`, `AUTOPLAY_BOTH` ani `SIM_ENDLESS`.

| Údaj | Výsledek |
|---|---|
| Datum / zařízení | |
| Délka zápasu (min:s) | |
| Vlna prvního leaku | |
| Vlna prvního získaného diamantu | |
| Konečná vlna | |
| Důvod konce zápasu | |

## Automatický smoke test VS BOT na PC

PowerShell z kořene projektu:

```powershell
Remove-Item Env:SIM_ENDLESS, Env:GAME_SPEED, Env:AUTOPLAY_BOTH, Env:DEV_CHEAT -ErrorAction SilentlyContinue
$env:AUTOPLAY = "1"
$env:AUTOPLAY_EXIT_ON_GAME_OVER = "1"
$env:AUTOPLAY_TIMEOUT_SECS = "600"
$env:HIDDEN_WINDOW = "1"
cargo run
```

Jde o skutečný režim `VS BOT`, nikoli sandbox; `HIDDEN_WINDOW` pouze přesune okno mimo obrazovku. Úspěch znamená exit code `0` a řádek `SMOKE_RESULT` s režimem, poslední vlnou, vítězem, důvodem konce, herním časem, reálným časem a prvním zaznamenaným leakem. `SMOKE_TIMEOUT` nebo jiný nenulový exit code znamená neúspěšný/neukončený běh; limit je 600 sekund reálného času. Bot používá náhodné volby, výsledek proto není deterministický. `first_leak` zaznamenává první zpracovaný leak; při dvou leacích ve stejném simulačním kroku nemusí jeho strana určovat pořadí ECS dotazu.

Tento smoke ověřuje legitimní výsledek normálního zápasu, ne přežití do 30. vlny. Pozdní vlny, finálního bosse a sudden death ověřují cílené automatické testy zvlášť. První lidské měření na telefonu zůstává bez zrychlení.

### Automatický výsledek (PC, 2026-12-04)

- Režim `VS BOT`, bez zrychlení, `SIM_ENDLESS`, `AUTOPLAY_BOTH` a `DEV_CHEAT`.
- Výsledek: Bot vyhrál ve vlně 2 vyčerpáním životů; první leak byl na vlně 1 na straně Player.
- Herní čas 53,82 s; reálný čas 54,76 s. Náhodné volby bota znamenají, že výsledek není deterministický.
- Jde o skrytě spuštěný desktopový smoke test, ne o vizuální kontrolu ani test na telefonu.

## Android debug APK

PowerShell z kořene projektu (NDK 27.1 je nutné mít nainstalovaný):

```powershell
$env:ANDROID_NDK_ROOT = Join-Path $env:ANDROID_HOME 'ndk\27.1.12297006'
$env:CARGO_PROFILE_DEV_DEBUG = "0"
$env:CARGO_PROFILE_DEV_OPT_LEVEL = "2"
cargo apk build --lib --target aarch64-linux-android
```

Ověřený výstup: `target\debug\apk\Future Line TD.apk` (122 MiB), arm64-v8a, `com.example.futurelinetd`, min SDK 21 / target SDK 34. APK prošel kontrolou zarovnání a `apksigner verify`; manifest obsahuje štítek `Meme TD 1v1`. Jde o debugovatelný interní build podepsaný lokálním Android debug klíčem, nikoli distribuční release. Release profil vyžaduje samostatný release keystore; žádný klíč ani heslo není uložen v repozitáři. APK nebyl instalován ani spuštěn na telefonu, takže telefonní checklist výše zůstává k ručnímu ověření.
