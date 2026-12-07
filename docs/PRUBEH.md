# Průběh projektu

## Finální datum

- Doplní se po dokončení projektu.

## Zápisy průběhu

### 2026-11-23 – Začátek

- Projekt spuštěn. Další kroky a změny se budou doplňovat sem podle domluvy.

### 2026-11-28 – Testovací režim

- Po HRAT se vybírá režim: VS BOT nebo TEST.
- TEST: jen vlastní hrací pole, všech 25 věží, neomezený gold i diamanty, životy se nepočítají,
  creepi z panelu S jdou kdykoli na vlastní lajnu, tlačítko VLNA +1 pošle automatickou vlnu,
  PRODAT = okamžitě ROZBÍT. Rank se zkouší přes UPGRADE (gold je neomezený).
- Opraven pád u věže DJ (zkratka názvu se 2 písmeny).

### 2026-11-28 – Vyvážení ke 30. vlně, 34 jednotek, balíček

- Zjištění: bot proti botovi skončil v 8. kole. Vlny rostly mnohem rychleji než gold
  (vlna 30 měla creepy po ~334 000 HP), vlny 16–30 se počítaly jako HP jednotky × 2,5 × škála × pojistka.
- Nová křivka: HP vlny ≈ 1× (vlna 20) až 2,2× (vlna 30) goldu ve věžích podle modelu ekonomiky.
  Vlny 7–15 nižší a plynulé, vlny 16–34 = HP jednotky × 0,25 × škála, pojistka až po 30. kole.
- Jednotky: HP za gold roste s cenou (2,0 → 3,8); dřív byly prostřední jednotky horší než DAVID.
  Nové jednotky 31–34: TITAN, BANSHEE, HIEROPHANT, OVERLORD. Panel S je seřazený podle ceny.
- Balíček: funkce `deck_is_complete` + testy (vždy 4 Basic + 2 Special, žádná věž dvakrát).
- Bot od 3. kola investuje do income i bez plného bludiště; opraven pád bota bez goldu na věž.
- Simulace bot vs bot (`SIM_ENDLESS=1 GAME_SPEED=5`): zápas běžel do 51. kola bez pádu, income ve 20. kole
  100–220 / 7 s, věže 3–5 tisíc g. Boti ale propouštěli creepy už od 1. kola (tehdy si ještě rozbíjeli bludiště spojováním,
  při 5× rychlosti se asi míjí střely), takže skutečnou obtížnost 15.–30. kola je potřeba ověřit hraním.
- Dokumentace přepsaná (DESIGN, PLAN, nové README).

### 2026-11-28 – Finální GDD, konec spojování věží

- Platí finální GDD „Meme TD 1v1“ (verze 1.0). Podle něj se věže **nespojují**, rank se kupuje jen upgradem za gold
  (proto balíček 4 Basic + 2 Special).
- Odstraněno spojování: tah věže na věž, nesení věže Enterem i duch přetahované věže. Enter na věži teď věž vylepší.
- Bot místo spojování vylepšuje věže za gold (nejnižší rank první).
- Dokumentace: GDD je hlavní zdroj pravdy, do DESIGN.md přibyl seznam rozdílů kódu proti GDD a do PLAN.md krok
  „převod na finální GDD“. Dnešní přeladění vln a 34 jednotek GDD nedodržuje a při převodu se nahradí.

### 2026-11-28 – Převod na finální GDD

- Data GDD v `src/wave_def.rs`: 10 typů creepů, 6 bossů, tabulka vln 1–30, 10 posílaných jednotek, ekonomika,
  životy, damage typy a diamanty. Staré tabulky (34 jednotek z WC3 mapy, vlastní křivka vln) jsou pryč.
- Ekonomika: +3 / tick (max 40), kill gold 2–4, boss 150, gold za přeživší vlnu, prodej 70 / 50 %.
- Diamanty (domluveno): zabitý boss = diamant, propuštěný = diamant soupeři; stavba i upgrade Special = 1 diamant;
  kdo diamanty nepotřebuje, dostane 400 g.
- Životy: boss 3, od vlny 26 leak −2 / +1, po vlně 30 rozhodují životy → leaky → čas zabití bosse → sudden death.
- Creepové se schopnostmi (štít, regenerace, kopie, aura rychlosti, náhodná rychlost, enrage), bossové se schopnostmi
  (fyzický štít, aura rychlosti, debuff věží, vypínání věží, omráčení, tři fáze Mámy).
- 5 damage typů (125 / 75 %), slow cap 50 %, bossové mají poloviční CC.
- Hlídač Pepa: 10 s na opravu zazděné cesty, pak prodá nejdražší blokující věž. Max 75 věží, nestaví se pod creepy.
- Domluvené odchylky od GDD: mapa zůstává 7 × 14, poslané jednotky vyběhnou hned, technika zůstává Bevy.

### 2026-11-28 – Obtížnost pro mapu 7 × 14

- Simulace bot vs bot s čísly z GDD: s plným HP i s polovičním propouštěli boti skoro celé vlny už od 1. vlny
  (1. vlna z GDD má 19× víc HP než ta stará). GDD počítá s dlouhou hadovkou 16 × 12.
- Vyzkoušené kombinace dosahu věží (0,5 / 1,0) a HP (0,15–0,5). Zvoleno: dosah zůstává 0,5, HP všech creepů × 0,2
  (`MAP_HP_SCALE` ve `wave_def.rs`). Tabulky GDD zůstávají beze změny, násobí se až při spawnu.
- Na ladění jdou obě čísla přepsat proměnnými prostředí `MAP_HP_SCALE` a `MAP_RANGE_SCALE`.


### 2026-11-29 – Meme názvy, staty ze stat-sheetu, větší mapa

- Věže, posílané jednotky a bossové dostali meme / troll názvy ze stat-sheetu (Packet Bomb, Alt+F4, sudo ban, Rush B, L + ratio, Páteční deploy…).
- Věže mají ceny, damage, interval a dosah ze stat-sheetu; dosahy jsou přímo v políčkách (mapový násobek 0,5 zrušen). Nové násobky ranků.
- AFK Farma vyplácí každou 5. vlnu 30–200 g podle ranku, Těžař v prohlížeči 8 / 14 / 22 g za vlnu. Všechny věže střílí.
- Income cap 40 za tick zrušen.
- Mapa zvětšena na 9 × 16 (o 2 řady nahoru a 2 sloupce), bludiště bota se počítá od výšky mapy.

### 2026-12-04 – Anglické názvy a příprava playtestu

- Hráčské názvy věží, creepů, posílaných jednotek a bossů sjednoceny podle finální tabulky; UI věží čte kanonický název z definice. Test porovnává `ALL_TOWERS` s `get_tower_def(...).name`.
- Popisy schopností a bossí hlášky převedeny do angličtiny a srovnány s implementací. Bez změny mechanik, ID, ranků, cen, HP nebo uložených dat.
- Ověřeno: `Clicker Farm` dostávala bonus rychlosti i sousedním jiným věžím. Nyní bonus dostávají jen sousední `Clicker Farms`; test pokrývá dvojici farem, `Aimbot.exe` i nepodpořenou farmu.
- Zaznamenané rozpory: popis `Needle Firewall` sliboval snížení armoru, ale implementace aplikuje +10 % poškození z věží na 2 s; popis `Loading: 99%` (interní ID `MRAZAK`) sliboval auru −10 % rychlosti útoku, která v implementaci není. Text byl upraven podle skutečného chování, balanc se neměnil.
- `PLAN.md` nyní odděluje historické hodnoty od platných (mapa 9 × 16, dosah 1,0, income bez capu, Basic R7 / Special R3). Přidán [PLAYTEST.md](PLAYTEST.md) pro telefonní TEST checklist a záznam VS BOT.
- Ověření: `cargo check` prošel; `cargo test` prošel (34 testů). `cargo fmt --check` neprošel kvůli rozsáhlým rozdílům rustfmt v projektu včetně nedotčených modulů; celý projekt nebyl hromadně přeformátován.
- Ručně zbývá ověřit čitelnost na telefonu a odehrát nezrychlený zápas VS BOT bez `SIM_ENDLESS`; výsledek zatím není změřen.

### 2026-12-04 – Výsledky zápasu, pauza a Android build

- Potvrzené chyby a opravy: pozdní úmrtí bosse po konci zápasu už nepřidělí odměnu; herní pauza zastaví příjem Browser Mineru, boj, pohyb střel a časovače stunů/prodeje; zrušený nebo tažený dotyk v panelu posílání už nekoupí jednotku. `CHEAT +50` je skrytý v běžném `VS BOT` a povolen jen při explicitním debug nastavení. Přidány regresní testy.
- Přidány integrační testy konce vlny/odměny, boss kill/leak a minibosse, timeout přeživších, sudden death, současných leaků, pauzy obou vlnových hodin a `TEST → menu → VS BOT`. `cargo check` prošel; `cargo test` prošel (54 testů).
- Nezrychlený automatický zápas `VS BOT` skončil ve vlně 2 vítězstvím bota kvůli vyčerpání životů. První leak byl Player ve vlně 1 po 26,34 s herního času. Celkem 53,82 s herního / 54,76 s reálného času. Výsledek bota je náhodný, ne deterministický.
- Otevřený design: creep přeživší timeout zůstává živý a může držet další vlnu otevřenou; jeho případný leak se řídí právě aktivní vlnou. GDD neurčuje, zda má přežít, zmizet, nebo být započten jinak, proto chování nebylo změněno.
- Otevřená pravidla: při leaku obou hráčů ve stejném kroku s jedním životem se nejprve zpracovaný leak stane rozhodujícím; vítěz tak závisí na pořadí ECS dotazu. Pozdější leak vítěze už nezmění. GDD pořadí neurčuje.
- `cargo fmt --check` neprošel: rozdíly rustfmt jsou v 19 Rust modulech, včetně nedotčených; nedošlo k plošnému formátování. Telefonní UI, dotykové akce a aplikace po návratu z pozadí nebyly ručně ověřeny.
- Android: manifest používal nepodporovaný klíč `package_name`; `cargo-apk` jej ignoroval a vytvořil výchozí ID. Opraven na `package` a přidán štítek aplikace `Meme TD 1v1`. Příkaz `cargo apk build --lib --target aarch64-linux-android` s lokálním NDK a odlehčeným dev profilem uspěl; vznikl `target/debug/apk/Future Line TD.apk` (122 MiB, arm64-v8a, `com.example.futurelinetd`, min SDK 21 / target 34). Zarovnání i podpis ověřeny, APK ale nebyl instalován ani spuštěn. Release build nebyl vytvořen, protože vyžaduje samostatný release keystore; klíče ani hesla nebyly přidány do repozitáře.

### 2026-12-05 – Užší mapa, čitelný gold, kruh dosahu, dosah z upgradu

- Mapa zúžena o 2 sloupce na **7 × 16** (`constants::COLS` 9 → 7), lajna je méně otevřená a líp se brání. Bludiště, kamera i bot se přizpůsobí samy, protože počítají z `COLS`.
- Horní lišta je vyšší (44 px) a počet goldu je velký (24 px, zlatá barva) s kratším popiskem `G: 250` (v TESTu `G: neomezene`); prvky pod lištou se posunuly o 8 px níž.
- Nabídka věží k postavení svítí barvou věže, když na ni je gold (u Special i diamant); na co gold není, zůstává tmavá. Držená věž má pořád hnědé zvýraznění.
- Oprava kruhu dosahu: dokud hráč držel budovu na stavbu (výchozí stav), kruh ukazoval dosah držené budovy místo vybrané věže. Teď má vybraná věž přednost, takže kliknutí na věž vždy ukáže její skutečný dosah; náhled budovy pod kurzorem zůstává, když není vybraná žádná věž.
- Upgrade nově zvětšuje i dosah: Basic násobky 1,00 / 1,06 / 1,12 / 1,18 / 1,24 / 1,30 / 1,36 (dřív se mezi R1 a R2 dosah neměnil a R7 bylo jen +15 %), Special 1,00 / 1,08 / 1,16. Upraveny testy, které počítaly se starými hodnotami.
- Dokumentace přepsaná: DESIGN.md a PLAN.md uvádějí mapu 7 × 16 a nové násobky dosahu, PLAYTEST.md má nové body pro čitelnost G, svítící nabídku a kruh dosahu.
- Ověření: `cargo test` prošel (54 testů). Vizuální kontrola ve hře a na telefonu zůstává na hráči.

### 2026-12-05 – Glitch Injector se shaderem, Cooked a konec AFK Farmy

- `Clicker Farm` (druh 2) se jmenuje **Cooked**; popis Nerfky i damage tabulka v DESIGN.md mluví o sousední Cooked.
- **Glitch Injector** (druh 7) má vlastní shader: věž kreslí `assets/shaders/glitch_turret.wgsl` (trhání obrazu, rozkostičkované virus jádro, RGB rozpad, CRT řádkování) a jeho střela `assets/shaders/glitch_bullet.wgsl` (datový hrot s pixelovým chvostem, průhledné okolí). Oba shadery mají čas v uniformu a sdílené materiály `GlitchTurretMaterial` / `GlitchBulletMaterial` ve `src/fx.rs`; věž si vzhled vymění systémem `glitch_tower_visual_system` (platí i po upgradu, protože upgrade věž respawnuje).
- Glitch Injector je nově **rychlý na krátkou vzdálenost**: damage 5, interval 0,30 s, dosah 1,20 políčka (dřív 6 / 0,65 / 1,75), jed 2 dps na 4 s zůstává.
- Synergie: každý další Glitch Injector v dosahu dá **+10 % attack speed**, dva a víc navíc **+10 % dosahu**. Zaklád se bere z definice věže, takže se bonusy nekupí; počítají se jen věže stejné strany a systém ignoruje sebe sama.
- **AFK Farma (druh 14) je z hry odebraná**: zmizela z balíčku i TEST nabídky, z katalogu věží, z výplaty za vlnu (`afk_farm_payout`), z popisů i z testů. ID 14 zůstává neobsazené, aby se neměnila ID ostatních věží.
- Ověření: `cargo check` bez chyb, `cargo test` 54 testů (přibyl test synergie `glitch_injectors_speed_each_other_up_and_two_add_range`), oba WGSL shadery prošly parsováním i validací v naga. Vzhled ve hře ani na telefonu jsem neviděl.

### 2026-12-05 – Načítání: 99 % je plošné a zamrazí podle ranku, nová ledová střela

- `Loading: 99 %` (druh 8) má plošný útok: dostal splash 0,85 políčka, takže zasahuje víc creepů naráz.
- Mrazení už není jen 25 % šance na R7: **za každý útok zamrazí až tolik cílů, kolik je rank** (R1 = 1, R2 = 2 … R7 = 7) na 1,2 s. Vybírají se cíle nejblíž zásahu, bossové s imunitu na stun se přeskakují. Zpomalení 25 % zůstává.
- Střela má vlastní shader `assets/shaders/frost_bullet.wgsl` (ledový rampouch, proudící mrazivá mlha dozadu, jiskřičky, průhledné okolí). Materiál `FrostBulletMaterial` je vedle glitch materiálů ve `src/fx.rs` a čas se do něj píše každý snímek.
- Opraveno přepínání materiálů v poolu střel: když se stejná entita použije pro jinou věž, odstraní se i materiály ostatních shaderů, aby po strele nezůstal starý efekt.
- Popis věže a testy v `special.rs` srovnány s novým chováním.
- Ověření: `cargo test` 55 testů, `cargo check` bez chyb, shader prošel parsováním i validací v naga. Vzhled ve hře neověřen.

### 2026-12-05 – Shadery pro Cooked, Ctrl+Z a Aimbot.exe, slévání střel Cooked

- **Cooked** (druh 2, dřív Clicker Farm/Nerfka): vlastní shader věže `assets/shaders/cooked_turret.wgsl` (dvě přehřáté hlavně, zpětný ráz, střídání hlavní, pára, varovné pruhy, záběr rámem) a střela `assets/shaders/cooked_bullet.wgsl` (rozžhavené jádro s kouřovým chvostem). Místo obrázku `bullets/cannon.png` jede shader.
- **Slévání střel Cooked**: když jeho střela už letí, další výstřel se do ní přičte (damage se sečte) a nová entita nevznikne. Šetří to entity i práci každý snímek; kadence a DPS zůstávají stejné.
- **Ctrl+Z** (druh 13): shader věže s kinetickým beranidlem, nabíjením, úderem a tlakovou vlnou a střela jako tlakový srpek.
- **Aimbot.exe** (druh 10): shader věže se zaměřovacím HUD kruhem, laserem a zlatým crit výstřelem každou třetí ránu a zlatá průrazná střela se sonic ringem.
- Všechny shaderové materiály jsou v `src/fx.rs` (`ShaderMats`, 9 shaderů s časem v uniformu), věž si vzhled vymění `shader_tower_visual_system` a střely dostávají materiál v `tower_shoot`. Před novým vzhledem se z půjčené entity sundají všechny ostatní materiály, aby nezůstal starý efekt.
- Ověření: `cargo check` bez chyb, `cargo test` 55 testů, všech 6 nových WGSL shaderů prošlo parsováním i validací v naga. Vzhled ve hře neověřen.

### 2026-12-05 - BALICEK jde potvrdit i na telefonu

- Obrazovka BALICEK respektuje bezpecne okraje (`SafeInsets`): obsah ma padding podle systemovych list, takze tlacitko HOTOVO uz nelezi pod navigacni listou telefonu.
- Dylazdice vezi jsou kompaktnejsi (62x62, ikona 26, popis 8 px se zalamovanim do sirky), zmensen je i panel s popisem veze, aby se vsech 24 vezi veslo na jednu obrazovku v portrait rezimu.
- Kdyz balicek neni plny (4 Basic + 2 Special, zadna vez dvakrat), objevi se u HOTOVO cervena hlaska s tim, co chybi; po doplneni zmizi a HOTOVO zezelená.
- Overeno: `cargo check` bez chyb, `cargo test` 55 testu. Rozvrzeni na telefonu jsem nevidel.

### 2026-12-05 - Shaderove veze se otaceji za creepem, Cooked je citelnejsi

- Kazda shaderova vez (Glitch Injector, Cooked, Ctrl+Z, Aimbot.exe) ma vlastni material a v jeho uniformu uz leti i uhel mireni (`time.y`): hlava veze se plynule staci za nejblizsim creepem v dosahu (`turret_aim_system`, komponenty `TurretGfx` / `TurretAim`). Zakladna veze zustava stat, otaci se jen hlava.
- Cooked shader je svetlejsi a citelnejsi: kov hlavni i kabiny je vyrazne svetlejsi, varovne pruhy na zakladne jsou uzsi, takze vez uz nečte jako tmavy pruhovany ctverec; pri rane se hlava jemne otrese.
- Overeno: `cargo check` bez chyb, `cargo test` bez chyb. Vzhled ani mireni ve hre jsem nevidel (chybi `naga` pro validaci WGSL; zmeny jsou jen `params.time.y` misto puvodniho sin/cos uhlu).

### 2026-12-05 - Loading: 99% ma vlastni shader veze, Ctrl+Z a Aimbot.exe jsou citelnejsi

- `Loading: 99%` (druh 8) dostal chybejici shader veze `assets/shaders/loading_turret.wgsl`: ledova zakladna s primrzlym snehem, ukazatel nacitani plny na 99 % (posledni 1 % blika cervene a nikdy nedobehne), mrazici hlava se hroty, ktera se staci za creepem, svitici jadro a mrazivy opar. Drive mela tahle vez jen shader strely, takze vypadala jako barevny ctverecek.
- `Ctrl+Z` a `Aimbot.exe` mely stejny problem jako puvodne Cooked: kov zakladny, tela a hlavne byl temer cerny, takze vez vypadala jako tmavy ctverec. Barvy jsou zesvetlene (zakladna, telo, pisty, zbroj, hlaven, helma), silueta veze je tak citelna i na malem telefonu.
- Shaderova mrizka je tim sjednocena: vsech 5 shaderovych vezi (Glitch Injector, Cooked, Loading: 99%, Ctrl+Z, Aimbot.exe) ma vlastni shader veze i strely, hlavy se otaceji za nejblizsim creepem.
- Overeno: `cargo check` bez chyb, `cargo test` 55 testu, vsech 5 shaderu vezi proslo parsovanim i validaci v naga 23.1.0 (vcetne noveho `loading_turret.wgsl`). Vzhled ve hre ani na telefonu jsem nevidel.

### 2026-12-05 - Uklid shaderovych materialu vezi a horni lista, ktera se vejde na telefon

- Z `fx.rs` zmizely nepouzivane sdilene materialy vezi (`glitch_turret`, `cooked_turret`, `ctrlz_turret`, `aimbot_turret`, `loading_turret`): kazda shaderova vez ma od minule zmeny vlastni material, takze `ShaderMats` drzi uz jen ctverec a sdilene materialy strel.
- Novy `TurretMats` (mapa entita -> material) a `free_turret_mats_system` uvolni material veze, jakmile entita zmizi (`RemovedComponents<TurretGfx>`) - prodej, upgrade (ten vezi respawnuje) i konec zapasu. Opakovane upracování uz nenechava materialy lezet v `Assets`.
- Horni lista HUD byla na vysku 44 px, ale na uzke obrazovce telefonu se ctyri texty nevesly do jednoho radku: zalamovaly se pres sebe a pres radek s kolem (na fotce "Zivoty: 15 | Bot: (1050HP) BOSS License Audit" pres sebe). Lista ma 60 px a dva radky (gold + diamanty / zivoty + vlna), texty jsou 12 px, pod ni posunute ostatni prvky (odpocet 66, SOUPER 68, income 114, cheat 154).
- Text vlny je kratsi: `Vlna: 20/30 1050HP BOSS` (jmeno bosse se do listy neveslo a pretekalo pres ostatni udaje); sudden death je ` SD`.
- Overeno: `cargo check` bez chyb a warningu, `cargo test` 55 testu, shadery vezi prochazi naga. Vzhled listy na telefonu jsem nevidel.

### 2026-12-05 - Loading: 99% mrazí natrvalo, nabídka věží se zámkem, popisky a posílání jednotek

- Loading: 99% uz nezpomaluje (slow 0): kazda strela oznacuje nejblizsiho jeste neoznaceneho creepa a ten zustane zmrzly do konce kola (`Frozen`). Vez si pri dalsim vystrelu vezme dalsiho nejblizsiho neoznaceneho - plosny zasah zustava jen jako damage.
- Bossove se mrazi postupne kratsi dobu: 5 s -> 3 s -> 1,5 s -> 0,6 s, pak dostanou `FreezeImmune` a uz se nezmrazi. Resi `freeze_system` (strela jen prida `FreezeRequest`), pohyb stoji v `move_creeps_maze`.
- Nabídka věží ve hře: k balíčku jsou vidět i vsechny specialni veze, ale zamcene (tmave) - kdyz nejsou v balíčku nebo chybi diamant; kliknuti napise duvod do hlasky. Panel ma 5 sloupcu, aby se vesel na telefon.
- Popisky: kliknuti na vez v nabidce hned ukaze panel s nazvem, cenou (gold + diamant), poskozenim, dosahem, specialni schopnosti a typem - jeste pred postavenim; panel se posune nad nabídku, aby se neprekryvaly.
- Posilani jednotek: na telefonu pri pusteni prstu Bevy nikdy neda `Hovered` (dotyk uz neni aktivni), takze stara podminka nikdy neprosla. Klepnuti se ted vyhodnoti i pri `Interaction::None`, pokud se prst neposunul o vic nez 24 px. Duvod, proc to nejde (mimo kolo, malo goldu, limit vlny), se ukaze jako hlaska ve hre misto `println!`.
- Overeno: `cargo check` bez chyb a warningu, `cargo test` 55 testu. Ve hre ani na telefonu jsem to nevidel.

### 2026-12-05 - Shaderove veze bez obriho textu, mireni a strelba podle skutecnych ran, posilani jednotek na telefonu

- **Obri text pres obrazovku po postaveni shaderove veze**: `shader_tower_visual_system` zvetsoval celou entitu veze (`Transform.scale` = 54) a s ni i jeji deti - text `R1` a zkratku nazvu (`COO`), ktere pak zabraly pul displeje. Vez uz se neskaluje, velikost dava vlastni mesh `ShaderMats::turret_quad` (policko - 2 px). Shaderove veze navic nemaji zkratku nazvu, poznaji se podle vzhledu.
- **Mireni hlav bylo zrcadlove**: UV v Bevy roste dolu, svet nahoru, takze vez mirila na creep nahore dolu a naopak. Vsech 5 shaderu vezi (Glitch Injector, Cooked, Ctrl+Z, Aimbot.exe, Loading: 99%) otaci osu Y.
- **Animace strelby jen pri skutecne rane**: hlavne, zablesky a tlakove vlny dřív bezely porad dokola, i kdyz vez nemela cil. Do uniformu jde `time.z` = sekundy od posledniho vystrelu (z `Tower::hit_count`) a `time.w` = pocet vystrelu + nabiti na dalsi ranu. Cooked strida hlavne podle sudeho/licheho vystrelu, Aimbot.exe ma zlaty crit na kazdy 3. vystrel (jako skutecny crit), Ctrl+Z se natahuje podle cooldownu a bouchne pri vystrelu, Loading: 99% dostal zpetny raz a mrazivy zablesk.
- **Posilani jednotek na telefonu**: `Touch::delta()` v Bevy 0.15 se nevynuluje, kdyz prst stoji (bez novych dotykovych udalosti zustava posledni pohyb). Kod deltu scital kazdy snimek, takze i klidne klepnuti "nabehlo" pres 24 px, bralo se jako tah a jednotka se neposlala. Klepnuti se ted meri jako vzdalenost od mista dotyku (`Touch::distance()`), stejne klepnuti na policko. Posouvani panelu S a kamery bere skutecny pohyb za snimek z noveho `utils::TouchMoves` - panel ani kamera uz neujizdeji, kdyz prst jen drzi.
- Novy vyvojovy prepinac `SHADER_DEMO=1` (s `AUTOPLAY=test`) postavi vsech 5 shaderovych vezi a pusti vlnu.
- Overeno: `cargo test` 56 testu (novy test potvrzuje, ze Bevy delta pri stojicim prstu zustava a `TouchMoves` hlasi 0). Na PC `AUTOPLAY=test SHADER_DEMO=1` se screenshoty: vsech 5 vezi ma velikost policka, zadny velky text, shadery se zkompilovaly bez chyb a Aimbot.exe miri na creepy spravnym smerem. Dotykove posilani na telefonu jsem nezkousel.


### 2026-12-05 - Nabidka vezi: nahore Basic, pod nimi Special

- Nabidka vezi ve hre ma dva oddily: v prvnim radku Basic veze z balicku, pod nimi Special veze (nejdriv dve z balicku, pak ostatni zamcene). Drive byly v jednom zalamovanem seznamu, takze se Basic a Special michaly v jednom radku. V TEST rezimu plati totez, radky se zalamuji po 9.
- Overeno: `cargo test` 56 testu, screenshot VS BOT na PC (radek 4 Basic, pod nim 2 radky Special).

### 2026-12-06 - Nove veze "Toner Defence" (5 frakci x 6 + 5 Special), posilani bez limitu

- Cely seznam vezi nahrazen navrhem "Toner Defence" (verze 1): 5 frakci (Trolls, Programs, Antivirus, Viruses, Hardware) po 6 Basic vezich v poradi zaklad / boss / skupina / slow / DoT / power-up (ID 1-30) a 5 globalnich Special budov (ID 31-35). Staty a schopnosti jsou v DESIGN.md (katalog vezi).
- Balicek dal 4 Basic + 2 Special, Basic z libovolnych frakci. Frakcni bonus podle poctu ruznych typu jedne frakce v balicku: 2 = +2 %, 3 = +3 %, 4 = +5 % damage.
- Basic ma 7 ranku: cena kroku 1 / 1,5 / 2 / 2,5 / 3 / 4 x cena R1 (do R7 celkem 15x), DPS x15,63, utoky/s x1,85, dosah x1,25. Slow a power-upy rostou do 1,25x.
- Special budovy maji jen 3 ranky (+4 / +7 / +10 %) a plati globalne pro vsechny vlastni veze: Accounting Daemon (income), Toner Booster (damage), Network Repeater (dosah), Clock Generator (utoky/s), Express Router (rychlost poslanych jednotek, zamkne se pri odeslani). Na mape jen 1 kopie od kazde; stavba i upgrade dal stoji diamant.
- Novy boj: rezimy cileni (nejblizsi / nejsilnejsi / nejslabsi / nezpomaleny / bez DoT), veze s bonusem za stejny cil ho drzi, splash s podilem rany a limitem cilu, multishot (DDoS Swarm), plosny slow, DoT se silnejsi hodnotou a obnovenim, znacka Backdooru, power-upy na nejblizsi utocne veze (stejny druh se nescita, strop +30 %).
- Posilani: limit 12 jednotek a 2 mini-bossu za vlnu zrusen, posila se kolik chces. Income jednotek je ted 1-10 podle poradi (First! +1, Rush B +2 ... L + ratio +10).
- Shadery zustaly, presly na nove veze: Pop-up (Cooked), DDoS Swarm (Glitch Injector), Copypasta (Ctrl+Z), CRT Monitor (Aimbot.exe), Hourglass (Loading: 99%). Stare schopnosti (mraz Loading 99 %, DJ drop, teleporty, poprava, Browser Miner) jsou z kodu pryc.
- Obrazovka BALICEK: zalozky TROLLS / PROGRAMS / ANTIVIRUS / VIRUSES / HARDWARE / SPECIAL, vzdy je videt jen jedna skupina (6 velkych tlacitek), pod nimi radek "V balicku: ..."; bily okraj zalozky = mas z ni vez v balicku. Popis ukazuje frakci, roli, cenu a staty R1 / R7. Ve hre ma hrac v nabidce jen svych 6 vybranych vezi (4 Basic nahore, 2 Special pod nimi), cizi Special se uz neukazuji. Novy vyvojovy prepinac `AUTOPLAY=deck` otevre rovnou BALICEK (screenshoty jdou i tam).
- Dosah: navrh pocita s vetsi mapou, dosahy se na lajne 7 x 16 nasobi 0,85 (`TOWER_RANGE_SCALE`). Simulace bot proti botovi (pruniky obou stran ve vlnach 10-21): pri 0,65 10-88 na vlnu (horsi nez stare veze), pri 0,85 0-18, pri 1,0 0-25; stare veze 13-38. Vlny 1-9 propousti boti hodne u vsech verzi (i u starych vezi), vlny 26-30 jsou tezke (45-86).
- Zjednoduseni proti navrhu jsou vypsana v DESIGN.md pod katalogem vezi.
- Overeno: `cargo build` bez warningu, `cargo test` 60 testu (staty R1/R7, ceny ranku, frakcni bonus, power-upy a jejich strop, cileni, bonusy za stejny cil / bosse / vzdalenost, income bonus se zlomky, 1 kopie Special, income sendu 1-10), screenshot TEST + SHADER_DEMO na PC. Na telefonu ani v rucni hre jsem to nehral.
- Barvy frakci (2026-12-07): kazda frakce ma svou barvu a kazda jeji vez vlastni odstin (`FACTION_SHADES` v `tower_def.rs`): Trolls modra, Programs cervena, Antivirus zluta, Viruses cerna (tmave sede, aby byly na tmavem poli videt), Hardware zelena. Barvi se ctverecek veze, strely i zalozky v BALICKU. Special budovy si nechaly svoje barvy.
- Special budovy za diamant (2026-12-07): uz se nestavi na mapu a nestoji gold. Za kazdy diamant (boss) se koupi Special budova z balicku (R1) nebo se vylepsi o rank (max R3). Postavene budovy jsou symboly pod cilovou carou lajny (`src/special_slots.rs`), klepnuti na vlastni symbol = koupit / vylepsit, zluty ramecek = mas diamant. Kamera jde pod lajnu sjet o 180 px (driv 100). Po zisku diamantu hra napise, kde ho utratit. Bot diamant hned utrati (nejdriv obe budovy, pak vylepsuje nizsi rank). 6 bossu = 6 diamantu = obe budovy na R3; bonusy +4 / 7 / 10 % zustaly. V nabidce stavby jsou uz jen 4 Basic veze. Overeno: `cargo test` (60), simulace bot proti botovi (kupuji na vlne 5, 10, ...), screenshot symbolu pod cilem. Na telefonu neoverene.
- Projite creepy se vraci (2026-12-07): creep, ktery projde a vezme zivoty, nezmizi, ale jde znovu odshora te same lajny se zbylym HP (komponenta `Leaked`); pri dalsim pruchodu bere zivoty znovu. Plati i pro poslane jednotky. Boss, ktery uz jednou prosel, diamant nedava (ani pri zabiti, ani pri dalsim pruchodu); poprve propusteny boss da diamant souperi jako driv. V TESTu a po konci zapasu projite creepy dal mizi. Overeno: `cargo test` (60, upravene testy pruchodu a bosse). Simulace bot proti botovi (3 zapasy): bot, ktery na zacatku hodne propousti, prohraje uz ve vlne 1, 2 a 5 - creepy mu zivoty berou dokola. Hrac s bludistem Programs vyhral vsechny tri.
- Tvary vezi (2026-12-07): podpurne (power-up) veze jsou trojuhelniky, veze co davaji damage kosoctverce, Special budovy pod cilem hvezdy (`src/shapes.rs`); barvy frakci zustaly, kazdy tvar ma cerny obrys. Shaderove veze maji pod sebou kosoctvercovou podlozku v barve frakce. Na tmavych vezich (Viruses) je zkratka bila. Projite creepy se vraci bez omezeni (domluveno). Overeno: `cargo test` (62), screenshoty kosoctvercu a hvezd z PC; trojuhelnik jsem na screenshotu nevidel (bot podpurne veze nestavel).
- Tvary i v UI (2026-12-07): BALICEK a nabidka stavby ukazuji vez jako jeji tvar (obrazky z `shapes::setup_shape_images`, barvi se barvou veze; v nabidce je tvar tmavy, kdyz neni gold). Skupinove veze (3. ve frakci: Copypasta, Recycle Bin, Defragmenter, DDoS Swarm, Keyboard) maji dvojity obrys na mape i v UI. Overeno: `cargo test` (63), screenshoty BALICKU, TESTu (vsech 30 vezi) a zapasu.
- Slow veze (2026-12-07): obraceny trojuhelnik (Bait Post, Hourglass, Firewall, Lag Spike, Cooling Fan) na mape i v UI. Overeno: `cargo test` (63), screenshot nabidky v TESTu.
