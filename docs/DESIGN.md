# Meme TD 1v1 – design v kódu

> **Hlavní zdroj pravdy je finální GDD „Meme TD 1v1 – Finální GDD“ (verze 1.0, zamknuto).** Tento dokument popisuje,
> jak je GDD převedené do hry, co jsme k němu domluvili navíc a kde se kód od GDD zatím liší (sekce **7**).
> Když se tento dokument a GDD rozcházejí a nejde o domluvenou odchylku, platí GDD. Poslední úprava: **2026-12-05** (mapa 7 × 16, velký počet G, svítící nabídka věží, kruh dosahu, upgrade zvětšuje dosah, Glitch Injector a ledová střela Načítání: 99 % se shaderem, Clicker Farm = Cooked, AFK Farm odebrána).

## 1. Vize

Online **1v1 Line Tower Defence** v meme stylu: oba hráči dostanou stejnou vlnu ve stejný čas, staví průchozí bludiště,
posílají soupeři creepy za income a přetahují se o životy. Pod memy poctivá Legion TD matematika. **Žádné pay-to-win.**
Zápas trvá **20–30 min**: vyhrává, kdo dostane soupeře na 0 životů, nebo má víc životů po vlně 30.

## 2. Co je hotové v kódu (Bevy, Android + PC)

- menu: **HRÁT → VS BOT / TEST**, **BALÍČEK** (vždy 4 Basic + 2 Special)
- dvě pole 7 × 16, stavění bludiště, Hlídač Pepa hlídá průchodnost
- 14 Basic + 10 Special věží (GDD 7 a 8), ranky 1–7 / 1–3 jen **upgradem za gold** (věže se nespojují)
- **10 typů creepů** se schopnostmi (GDD 9), **vlny 1–30** z tabulky GDD 10, **6 bossů** (GDD 11)
- **10 posílaných jednotek** (GDD 4.4) s limity, tick income bez capu, diamanty za bosse
- **5 damage typů** (GDD 5), životy a sudden death po vlně 30 (GDD 2)
- bot (staví, vylepšuje, posílá), testovací režim
- UI pro hraní: velký zlatý počet **G** v horní liště, v nabídce svítí věže, na které je gold
  (u Special i diamant), kliknutí na postavenou věž ukáže **kruh dosahu** a při najetí na UPGRADE i dosah po vylepšení

## 3. Rozhodnuto

### A. Zápas, kola a životy (GDD 2)

- Vlna přijde na obě lajny ve stejný čas. Před 1. vlnou je **15 s na stavbu**, mezi vlnami pauza **7 s**.
- Vlna končí, když z obou lajn zmizí její creepové, nejpozději po 60 s (vlna 30 čeká, až dojdou všichni).
- **Životy**: start 15 : 15, celkem 30, max 30. Průchod: malý creep −1 / +1 soupeři, velký (elite) −2 / +2, **boss −3 / +3**.
- **Od vlny 26** projitý creep bere aspoň 2 životy, ale soupeři přidá o 1 méně (bere 2 → dá 1, boss bere 3 → dá 2).
- **Projitý creep nezmizí**: vezme životy a jde lajnou znovu odshora se zbylým HP. Při dalším průchodu bere životy znovu, dokud ho někdo nezabije (platí i pro poslané jednotky). Kolo proto čeká i na vracející se creepy (nejdéle 60 s, pak běží dál do dalšího kola).
- Vyhrává, kdo dostane soupeře na 0.
- **Po vlně 30**: víc životů vyhrává. Při shodě rozhoduje víc způsobených leaků, pak rychlejší zabití posledního bosse.
  Když je i to stejné, jede **sudden death**: vlny pokračují s +30 % HP za vlnu a **první průchod = konec**.

### B. Ekonomika (GDD 4.1–4.3)

- **Start 250 g** (GDD počáteční gold neuvádí; domluveno 2026-11-28).
- **Tick income každých 7 s**: base **+3**, k tomu income z poslaných jednotek. **Cap není** (zrušen 2026-11-29). Běží pořád, i mezi vlnami.
- Income z poslané jednotky se poprvé vyplatí při **dalším ticku**.
- **Gold za zabití**: 2–4 podle typu creepa (Wojak, Zoomer, Brambora, Kopírovací Bot 2; Karen, Wi-Fi Upír, Influencer, AdBlock, Optimalizátor 3; Zombi, Chad 4), **boss 150**. Poslané jednotky nedávají nic.
- **Gold za přeživší vlnu** podle tabulky vln (45 g ve vlně 1 … 330 g ve vlně 25). Vzorec 25 + 3 × vlna z GDD 4.1 tabulce neodpovídá, platí tabulka.
- **Prodej věže**: **70 %** zaplaceného goldu před vlnou, **50 %** během vlny. Diamanty se nevrací. Prodej trvá 3 s.

### C. Diamanty (GDD 4.2, upřesněno 2026-11-28)

- Diamant dává **zabitý boss**. Když bosse propustíš, diamant dostane **soupeř**. Boss pak jde znovu, ale za jeho zabití ani za další průchod už diamant nikdo nedostane (gold za zabití ano).
- **Special budovy se nestaví na mapu.** Za každý diamant (boss) hráč koupí Special budovu z balíčku (R1), nebo ji vylepší o rank (R2, R3). **Stojí jen 1 diamant, žádný gold.** Postavené budovy jsou vidět jako symboly **pod cílovou čarou** lajny (u hráče i u bota); klepnutí na vlastní symbol = koupit / vylepšit. Kamera jde pod cíl sjet o 180 px. Hra po zisku diamantu napíše, kde ho utratit. Bot každý diamant hned utratí (nejdřív postaví obě, pak vylepšuje tu s nižším rankem).
- Bossové jsou ve vlnách 5, 10, 15, 20, 25 a 30, tedy 6 diamantů = přesně obě Special budovy na R3. Na vlně 5 si hráč jednu postaví, na vlně 10 buď postaví druhou, nebo vylepší první. Kdo už diamanty nepotřebuje, dostane za bosse místo diamantu **400 g**.

### D. Balíček a věže (návrh „Toner Defence“, verze 1, přijato 2026-12-06)

- Do zápasu **vždy přesně 4 Basic a 2 Special** (obrazovka BALÍČEK jinak nepustí, žádná věž dvakrát). Basic typy jdou brát **z libovolných frakcí**. Bot losuje podle stejného pravidla.
- Kopií vybraných Basic věží jde postavit kolik chceš (za gold). Každá Special budova je jen jedna (symbol pod cílem).
- **5 frakcí po 6 Basic věžích**: v každé 3 útočné (základ, boss, skupina) + slow + DoT + power-up. Každá frakce má vlastní čistý build na 30 vln.
- **Věže se nespojují.** Rank Basic věže se kupuje **upgradem za gold**; upgrade nemění bludiště. Basic má **7 ranků**, Special **3** (za diamant).
- Basic: cena kroku na další rank = 1,0 / 1,5 / 2,0 / 2,5 / 3,0 / 4,0 × cena R1 (celkem do R7 **15×**). Násobky vůči R1 (nikdy z předchozího zaokrouhleného ranku):

| Rank | DPS × | Útoky/s × | Dosah × |
|---|---|---|---|
| R1 | 1,0000 | 1,00 | 1,00 |
| R2 | 1,9040 | 1,12 | 1,04 |
| R3 | 3,2125 | 1,25 | 1,08 |
| R4 | 5,1520 | 1,40 | 1,12 |
| R5 | 7,7810 | 1,55 | 1,16 |
| R6 | 11,1860 | 1,70 | 1,20 |
| R7 | 15,6325 | 1,85 | 1,25 |

- Damage na zásah = DMG R1 × DPS× / útoky×. Tik DoT roste stejně jako damage na zásah. Síla slowu a procenta power-upů rostou lineárně z 1,00× (R1) na 1,25× (R7). Počet cílů splashe, chainu a multishotu s rankem neroste.
- **Slow**: platí jen nejsilnější (silnější přepíše a obnoví trvání, slabší se zahodí); strop 50 %. Bossům dobíhá 2× rychleji (GDD 5).
- **DoT**: na jednom creepovi jeden; silnější hodnota vyhraje, trvání se obnoví, obnovení neresetuje čas do dalšího tiku.
- **Power-upy**: dávají bonus nejbližším jiným útočným věžím v dosahu (ne power-upům ani Special). Stejný druh se na jedné věži nesčítá (bere se nejsilnější), různé druhy se sečtou, ale nejvýš **+30 %** na stat.
- **Frakční bonus** (+ damage věží té frakce, i DoT) podle počtu **různých typů** jedné frakce v balíčku: 2 = +2 %, 3 = +3 %, 4 = +5 %. Počítá se balíček, ne postavené věže. Special frakci nemají.
- **Special budovy** nestřílí a dávají **globální** bonus všem vlastním věžím (nebo ekonomice / sendům). R1 / R2 / R3 = **+4 / +7 / +10 %**. Stavba i každý rank stojí 1 diamant, gold ne (viz C).
- Návrh počítá s větší mapou (dosahy 3–4 políčka); na lajně 7 × 16 se dosahy násobí **0,85** (`TOWER_RANGE_SCALE`, přepíše `MAP_RANGE_SCALE`).
- Bonusy se násobí: aura bosse × frakční bonus × Special × power-up.
- **Max 75 věží** na hráče. Během vlny nejde stavět na políčko, kde stojí creep.

### E. Damage typy (GDD 5)

| Typ | Silný (125 %) proti | Slabý (75 %) proti | Věže |
|---|---|---|---|
| Fyzické | rychlým (Zoomer) | obrněným (Karen, Chad, Optimalizátor, Daňový Úřad) | Cooked, Caps Lock, Bass Boost, Ctrl+Z, „Skill issue.“, RGB přidává FPS, Těžař v prohlížeči, Desync |
| Průrazné | obrněným a bossům | štítům (AdBlock, Máma) | Firewall na jehlách, Aimbot.exe |
| Magické | obrněným a regeneraci (Wi-Fi Upír) | magické odolnosti (Optimalizátor) | Wi-Fi pro hosty, Glitch Injector, Načítání: 99 %, Řetězovej mail, Zrušit Premium, Přihlas se znovu, Script Kiddie, Mod na powertripu, Vrátit odesílateli |
| Výbušné | skupinám (splash) | bossům | Packet Bomb, CPU bez pasty, ZIP bomba |
| Čisté | – | – | Alt+F4, sudo ban |

- Navíc: Zoomer dostává od Načítání: 99 % +25 %, Tlustý Zombi od CPU bez pasty +25 %.
- Zpomalení má společný limit **50 %**. Bossové mají **o 50 % kratší** slow a stun.
- Zrušit Premium ruší štít; Mod na powertripu umlčí schopnosti bosse.

### F. Creepové (GDD 9)

| Creep | Rychlost | Schopnost |
|---|---|---|
| Wojak | 1,0× | žádná |
| Zoomer Doomer | 1,55× | rychlý, slabý na led |
| Tlustý Zombi z Lidlu | 0,6× | tank, slabý na oheň |
| Karen Manažerka | 0,85× | obrněná (fyzické 75 %) |
| Wi-Fi Upír | 0,95× | když 2 s nedostane zásah, léčí 1,5 % HP/s |
| Cringe Influencer | 1,0× | aura +10 % rychlost okolním creepům |
| AdBlock Rytíř | 0,9× | štít 30 % HP |
| Kopírovací Bot | 1,0× | po smrti 2 kopie s 20 % HP |
| Lagující Brambora | 0,8–1,3× | každé 3 s náhodná rychlost |
| Chad Kurýr Elite | 1,15× | obrněný, pod 50 % HP +25 % rychlost |
| Daňový Optimalizátor | 0,9× | je v tabulce vln, v seznamu creepů chybí → obrněný + magická odolnost |

HP mají creepové přímo z tabulky vln (sloupec „HP mod“ z GDD 9 se u vln nepoužívá).

### G. Vlny a bossové (GDD 10 a 11)

- Vlny 1–30 podle tabulky GDD 10 (počty, typy, odměny). **HP všech creepů se na mapě 7 × 16 násobí 0,2** (`MAP_HP_SCALE`, viz sekce 7). Vlny 29–30 jsou „smíšené“: střídá se všech 10 typů. Malí creepové ve vlně 30 jsou elite (leak 2).
- Bossové každou 5. vlnu:

| Vlna | Boss (původně) | HP GDD / na mapě | Co umí |
|---|---|---|---|
| 5 | Parental Control (Pan Učitel) | 2 800 / 560 | každých 8 s na 2 s −35 % fyzického dmg; tabule: věže v okolí střílí o 15 % pomaleji |
| 10 | Páteční deploy (Šéf z Práce) | 6 500 / 1 300 | pod 50 % HP +30 % rychlost; aura +20 % rychlost creepům |
| 15 | Komentáře pod buildem (Tchyně) | 13 500 / 2 700 | věže v okolí −15 % dmg |
| 20 | Licenční audit (Daňový Úřad) | 27 000 / 5 400 | obrněný; každých 7 s vypne 1 náhodnou věž v okolí na 2 s; když projde, sebere 100 g |
| 25 | Vynucený restart (Babička s Vařečkou) | 52 000 / 10 400 | rychlá 1,3×; každých 5 s omráčí věže v okolí na 1 s |
| 30 | Máma vytáhla router (Tvoje Máma Volá) | 100 000 / 20 000 | fáze 1: přivolává Kopírovací Boty; fáze 2: každých 8 s štít 15 % HP; fáze 3: +40 % rychlost, +20 % čistého dmg; každých 10 s vypne náhodnou věž na 3 s |

- Při příchodu bosse se dole ukáže jeho hláška.

### H. Posílané jednotky (GDD 4.4, upřesněno 2026-11-28)

- Posílá se **během vlny**, jednotka vyběhne **hned** na soupeřovu lajnu (domluveno, „příští vlna“ z GDD neplatí).
- **Posílat jde kolik chceš** (limit za vlnu zrušen 2026-12-06), omezuje jen gold. Poslané jednotky nedávají soupeři gold za zabití.
- Income: každá další jednotka v pořadí dá o 1 víc (1. = +1 … 10. = +10). Express Router zrychlí jednotku při odeslání; pozdější upgrade už poslané jednotky nezrychlí.
- HP = procento HP malého creepa vlny, která právě běží.

| Jednotka (původně) | Cena | Income / tick | HP vůči vlně | Leak | Vypadá jako |
|---|---|---|---|---|---|
| First! (Minion z Chatu) | 25 | +1 | 70 % | 1 | Wojak |
| Rush B (Zoomer Express) | 45 | +2 | 65 %, rychlý | 1 | Zoomer |
| Urgentní ticket (Karen Balíček) | 80 | +3 | 130 % | 1 | Karen |
| Soused na tvojí Wi-Fi (Wi-Fi Upír) | 120 | +4 | 115 % | 1 | Wi-Fi Upír |
| Anti-AdBlock (AdBlock Rytíř) | 165 | +5 | 120 % + štít | 2 | AdBlock |
| Pošli to dvěma lidem (Kopírovací Bot) | 220 | +6 | 110 % | 2 | Kopírovací Bot |
| Viewboti (Influencer Squad) | 300 | +7 | 120 % | 2 | Influencer |
| Same-Day Packet (Chad Kurýr) | 400 | +8 | 150 % | 2 | Chad |
| Příloha_FINAL_final.zip (Troll Tank) | 550 | +9 | 200 % | 2 | Tlustý Zombi |
| L + ratio (Mini-Boss Ratio) | 800 | +10 | 300 % | 3 | velký Chad |

### I. Hlídač Pepa (GDD 3)

- Když hráč zazdí cestu (z horní řady nevede cesta do cíle), Pepa se ozve („HELE, TADY TO NEJDE!“) a hráč má **10 s** na opravu.
- Když to neopraví, hra mu sama **prodá nejdražší blokující věž** za normální výkupní cenu.

### J. Režimy hry

| Režim | Co to je |
|---|---|
| **VS BOT** | zápas 1v1 proti botovi podle pravidel výše |
| **TEST** | hřiště: jen vlastní pole, všech 24 věží, neomezený gold i diamanty, životy se nepočítají, jednotky z panelu S kdykoli na vlastní pole bez limitu, VLNA +1 pošle další vlnu z tabulky, PRODAT = okamžitě ROZBÍT |

### Věže – katalog (30 Basic v 5 frakcích + 5 Special)

Staty R1: cena (g) / damage / útoky za s / dosah (políčka návrhu, ve hře × 0,85). Názvy jsou anglicky jako zbytek hry (bez diakritiky, výchozí font ji nemá). Damage typ podle role: základ fyzické, boss průrazné, skupina výbušné, slow / DoT / power-up magické.

| # | Věž | Frakce / role | Staty R1 | Co dělá |
|---|---|---|---|---|
| 1 | Caps Lock | Trolls / základ | 50 / 8 / 1,60 / 3,0 | levná rychlopalba |
| 2 | Banhammer | Trolls / boss | 95 / 42 / 0,56 / 3,3 | +25 % do bossů a mini-bossů, cílí na nejsilnějšího |
| 3 | Copypasta | Trolls / skupina | 85 / 14 / 0,90 / 3,1 | přeskočí na 2 další cíle do 1,3 pol. (65 %, pak ~42 %); shader Ctrl+Z |
| 4 | Bait Post | Trolls / slow | 65 / 6 / 1,00 / 3,4 | slow 24 % na 2 s, radši nezpomalený cíl |
| 5 | Flamewar | Trolls / DoT | 70 / 5 / 1,00 / 3,2 | DoT 4/s na 3 s, radši cíl bez DoT |
| 6 | Hype Chat | Trolls / power-up | 80 / 5 / 1,20 / 3,0 | nejbližší útočná věž v dosahu +18 % útoků/s |
| 7 | Document.txt | Programs / základ | 50 / 10 / 1,25 / 3,3 | bez podmínky, delší dosah |
| 8 | This PC | Programs / boss | 100 / 25 / 0,92 / 3,6 | 3. a další zásah do stejného cíle +25 %, drží cíl |
| 9 | Recycle Bin | Programs / skupina | 85 / 18 / 0,72 / 3,0 | splash 1,15 pol., až 3 další cíle za 45 % |
| 10 | Hourglass | Programs / slow | 70 / 5 / 0,85 / 3,3 | slow 16 % na 2 s cíl + až 2 creepy do 0,9 pol.; shader Loading: 99 % |
| 11 | Print Queue | Programs / DoT | 70 / 4 / 1,00 / 3,4 | DoT 5/s na 3 s, radši cíl bez DoT |
| 12 | Shortcut.lnk | Programs / power-up | 75 / 6 / 1,00 / 3,0 | nejbližší útočná věž v dosahu +12 % dosahu |
| 13 | Quick Scan | Antivirus / základ | 55 / 7 / 1,90 / 3,2 | velmi rychlá střelba |
| 14 | Deep Scan | Antivirus / boss | 100 / 40 / 0,60 / 3,8 | +20 % do cíle nad 50 % HP |
| 15 | Defragmenter | Antivirus / skupina | 90 / 16 / 0,85 / 3,2 | splash 1,3 pol., až 3 další cíle za 50 % |
| 16 | Firewall | Antivirus / slow | 75 / 6 / 0,80 / 3,1 | slow 18 % na 2 s cíl + až 6 creepů do 0,85 pol. |
| 17 | Quarantine | Antivirus / DoT | 75 / 6 / 0,85 / 3,4 | DoT 5/s na 3 s, regenerace cíle −35 % |
| 18 | Security Update | Antivirus / power-up | 85 / 5 / 1,10 / 3,0 | 2 nejbližší útočné věže +8 % damage |
| 19 | Pop-up | Viruses / základ | 50 / 6 / 2,10 / 3,0 | cílí na creepa s nejméně HP; shader Cooked |
| 20 | Trojan | Viruses / boss | 95 / 21 / 1,05 / 3,4 | každý 4. zásah do stejného cíle +80 %, drží cíl |
| 21 | DDoS Swarm | Viruses / skupina | 90 / 12 / 1,10 / 3,2 | zároveň střelí 2 další cíle v dosahu za 65 %; shader Glitch Injector |
| 22 | Lag Spike | Viruses / slow | 65 / 5 / 1,15 / 3,3 | silný krátký slow 32 % na 0,9 s |
| 23 | Worm | Viruses / DoT | 80 / 4 / 0,90 / 3,2 | DoT 5/s na 4 s |
| 24 | Backdoor | Viruses / power-up | 85 / 5 / 1,00 / 3,5 | zasažený cíl dostává 2 s +8 % přímého damage |
| 25 | Gaming Mouse | Hardware / základ | 55 / 9 / 1,50 / 3,1 | spolehlivý start |
| 26 | CRT Monitor | Hardware / boss | 100 / 47 / 0,50 / 4,0 | +20 %, když je cíl ve vnější polovině dosahu; shader Aimbot.exe |
| 27 | Keyboard | Hardware / skupina | 85 / 15 / 0,90 / 3,0 | splash 1,0 pol., až 3 další cíle za 45 % |
| 28 | Cooling Fan | Hardware / slow | 70 / 4 / 1,00 / 3,0 | slow 15 % na 1,5 s cíl + až 3 creepy do 1,0 pol. |
| 29 | Overheated CPU | Hardware / DoT | 75 / 5 / 0,90 / 3,0 | DoT 5/s na 3 s, polovina na 1 souseda do 0,8 pol. |
| 30 | Power Supply | Hardware / power-up | 85 / 5 / 1,00 / 2,8 | nejbližší útočná věž v dosahu +16 % damage |
| 31 | Accounting Daemon | Special | 1 diamant | +4 / 7 / 10 % goldu z každého income ticku (zlomky se schovají na další tick) |
| 32 | Toner Booster | Special | 1 diamant | +4 / 7 / 10 % damage všech vlastních věží (i DoT) |
| 33 | Network Repeater | Special | 1 diamant | +4 / 7 / 10 % dosahu všech vlastních věží |
| 34 | Clock Generator | Special | 1 diamant | +4 / 7 / 10 % útoků/s všech vlastních věží |
| 35 | Express Router | Special | 1 diamant | poslané jednotky o 4 / 7 / 10 % rychlejší (zamkne se při odeslání) |

Zjednodušení proti návrhu: Defragmenter a Keyboard mají kruhový splash místo vlny / kuželu, Firewall zpomalí creepy kolem zásahu jednou (ne trvalé pole), Cooling Fan kruh místo kuželu, Hype Chat dává bonus trvale (návrh: 3 s po každém 4. útoku), Worm nepřenáší DoT po smrti cíle, Backdoor nehlídá jednu značku na věž. Bossům se slow nezeslabuje, jen jim dobíhá 2× rychleji.

Parametry věží jsou v `src/tower_def.rs`, ID a popisy schopností v `src/special.rs`, boj v `src/systems/tower_combat.rs`, bonusy (frakce, power-upy, Special) v `tower_aura_system` (`src/systems/creep.rs`).

## 4. Otevřené otázky

- **Obtížnost na malé mapě**: HP je kvůli mapě 7 × 16 sníženo na 0,2 podle simulací bot vs bot (kalibrováno na 9 × 16, po zúžení mapy stojí za nové ověření). Ověřit hraním a doladit `MAP_HP_SCALE` (při zkoušení jde přepsat proměnnou prostředí `MAP_HP_SCALE`, dosah `MAP_RANGE_SCALE`).
- Délka zápasu (cíl 20–30 min), kdy hráči získají první diamant, které věže se nepoužívají (GDD 15).
- Tick 7 s není moc hektický? (Přepnutí na 10 s = konstanta `INCOME_TICK_SECS`.)
- Karty: +1,5 % dmg za level sbírky (max +13,5 %), matchmaking podle průměru 6 karet – zatím neimplementováno.

## 5. Pořadí práce (GDD 16)

1. ~~M0/M1 core v Bevy: věže, creepové, vlny 1–30, bossové, diamant, draft 4 + 2, bot~~ (hotovo, ladí se)
2. Ověřit balanc hraním, doladit.
3. M2: meme vizuál, zvuky, kill feed, Trollface při leaku.
4. M3: online (autoritativní server, Rust core + Godot klient podle GDD 14), ranked.
5. M4: karty, truhly, eventy.

## 6. Technické poznámky

- Všechna data a pravidla z GDD jsou v `src/wave_def.rs` (creepové, bossové, vlny, posílané jednotky, ekonomika, životy, damage typy, diamanty) – bez kreslení, aby šla později přesunout do Rust core.
- Spawn creepů, jejich schopnosti, bossové, Pepa, ekonomika kola: `src/systems/creep.rs`. Zásahy a damage typy: `src/systems/tower_combat.rs` a `src/systems/debuff.rs`.
- Stavba, upgrade, prodej, limity: `src/systems/tower_build.rs`. Bot: `src/systems/bot.rs`. Balíček: `src/deck.rs`.
- Režim zápasu: `GameMode` v `src/resources/mod.rs`, statistiky zápasu (limity posílání, leaky, sudden death): `MatchStats`.

## 7. Rozdíly kódu proti GDD

Domluvené odchylky (2026-11-28):

| Oblast | GDD | V kódu | Proč |
|---|---|---|---|
| Mapa | hadovka 16 × 12 | bludiště 7 × 16 (2026-12-05 zúženo ze 9 × 16 o 2 sloupce, dřív 7 × 14), dosahy přímo v políčkách | domluveno |
| HP creepů | tabulka GDD 10 | tabulka × 0,2 (vlny, bossové i poslané jednotky) | na krátké lajně jsou creepové pod palbou mnohem kratší dobu; simulace: s plným HP i s 0,5 boti propouštěli skoro celé vlny od 1. vlny, 0,15–0,25 dává rozumný začátek a těžký konec |
| Poslané jednotky | vyběhnou v příští vlně | vyběhnou hned do běžící vlny | domluveno |
| Diamanty | 1. a 2. diamant odemyká Special, upgrade diamant nestojí | Special se kupuje jen za diamant (stavba i každý rank), symbol pod cílem, nepotřebný diamant = 400 g | domluveno |
| Technika | Rust core + server + Godot | celé v Bevy, data GDD odděleně ve `wave_def.rs` | domluveno |
| Odměna za vlnu | vzorec 25 + 3 × vlna i tabulka | tabulka | rozpor v GDD |
| Start gold | neuvádí | 250 g | v GDD chybí |
| Income cap | max 40 za tick | bez capu | domluveno 2026-11-29 |
| Názvy a staty věží | GDD 7 a 8 | meme názvy a staty ze stat-sheetu (návrh k testování) | domluveno 2026-11-29 |
| Daňový Optimalizátor | ve vlnách, v seznamu creepů chybí | obrněný + magická odolnost | v GDD chybí |

Co z GDD v kódu ještě není:

- Hlídač Pepa nechodí po cestě jako postavička a cesta při zazdění nezčervená (jen hláška a odpočet).
- Bossové nemají vizuální tabuli / vařečku, Šéfa z Práce jde teleportovat bez omezení 8 s.
- DoT stack max 3× (Muchomůrka má podle GDD 7 až 5 stacků – nechali jsme 5).
- Kill feed, meme zvuky, Trollface při leaku, emote (GDD 13).
- Karty a matchmaking (GDD 6.3 a 12), online (GDD 14).
