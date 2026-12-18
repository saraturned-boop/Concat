<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Automatizált stúdió Shorts-videókhoz és hosszú videókhoz.</h3>

<p align="center">A VidPilot egyedül alakítja a nyersanyagot publikálásra kész kész videóvá: elemez, kiválasztja a pillanatokat, vág, feliratoz, stílust ad, exportál — a publikáláshoz való címmel, leírással és kulcsszavakkal. Egy Rust motor, két alkalmazás: <b>Windows</b> és <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Ford%C3%ADt%C3%A1s&labelColor=000000" alt="Fordítás állapota" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licenc-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licenc: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platformok-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platformok: Windows és Android" />
</p>

> **További nyelvek:** a 27 nyelv teljes listája az [angol verzióban](../README.md).

## Mire való a VidPilot

- **Shorts, Reels, TikTok — a hosszú anyagodból.** A motor maga nézi meg az anyagot: átírja, amit mondtak, megtalálja a legerősebb pillanatokat, automatikus átkeretezéssel minden arcot képben tart, kivágja a szüneteket és a töltelékszavakat, és a vágást egy dal ritmusára is rakhatja.
- **Hosszú videó, automatikusan kész.** Ugyanez az egy folyamat adja a teljes videót: vágás, feliratok, megjelenés, export — 4K 60-ig.
- **Minden videóhoz publikálásra kész csomag.** Generált cím, leírás és kulcsszavak, amelyek a kész fájllal mennek ki.

> [!NOTE]
> **Hol tart a projekt:** a motor és az alatta álló elemzősor a helyén van (lásd *Állapot*); az egykattintásos vezérlés és az automatikusan generált publikációs metaadatok aktív fejlesztés alatt állnak — ez a projekt ütemterve, és minden itt végzett változás ezt az irányt szolgálja.

## Kiemelt képességek

- 🚫 **Nincs vízjel. Nincs fiók. Nincs feltöltés.** Az anyagod sosem hagyja el a lemezedet: minden a saját gépeden fut, offline, a MI is.
- 🤖 **Motor, amely maga vág.** Pillanatok megtalálva, arcok követve és keretezve, szünetek és töltelékek kivágva, ütemek követve — egy kattintás mindet kész videóvá fűz (fejlesztés alatt mindkét alkalmazásban).
- 💬 **Automatikus feliratok** azon a nyelven, amelyen beszélsz, stílusozva és az idősávon, szóról szóra kiemelve.
- 🗣️ **Szövegfelolvasás és hangklónozás** helyben; vagy egy hang kiemelve a zajából hangizolációval és hangtisztítással.
- 🧍 **Háttér eltávolítása, kromakulcs, maszkok** — személyek és objektumok kivágva helyetted, az eszközön.
- ✨ **100+ effekt, szűrő és átmenet, 25 hangeffekt**, kulcsképek görbeszerkesztővel, sebesség-rampák és sebességgörbék.
- ✂️ **Kép pontosságú vágás:** többsávos, több idősáv, ripple, mágneses idősáv, visszavonás minden szerkesztésnél.
- 📤 **Export:** H.264, HEVC, AV1 a gép saját kódolóin, 4K 60 10 bitig.
- 🤝 **Végigtől végig szkriptelhető:** beépített MCP-kiszolgáló (`concat --mcp`, [docs/MCP.md](MCP.md)) — a Claude és más MI-ügynökök közvetlenül szerkeszthetik a projekteket; plusz JSON-RPC API és CLI.

## Állapot

| Kész | Folyamatban |
| --- | --- |
| Egy Rust motor, két kiadott alkalmazás (Windows, Android) — teljes szerkesztő + az automatizált elemzősor (átirat, pillanatok, személyek/át keretezés, ütemek, szünetek, töltelékek) | Az egykattintásos gyártási folyamat mindkét felületen |
| Az automatizálási felületek: MCP-kiszolgáló, JSON-RPC API, CLI, projektsablonok | Automatikusan generált cím, leírás és kulcsszavak |
| 27 nyelv, először helyi, offline MI-modellek | A publikációs csomag / segítség a feltöltéshez |

## Építés forrásból

Rust 1.95 vagy újabb kell (`rust-version` a `src/Cargo.toml`ban), FFmpeg 7+ fejlesztői könyvtárak, cmake és egy C++ fordító.

```sh
cd src
cargo run -p concat          # az alkalmazás ablaka
cargo test                    # a tesztkészlet
```

Androidhoz: a motor keresztfordítással készül a `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` és `scripts/android-libs.sh` szkriptekkel, majd `android-native/build-rust.sh` és `./gradlew assembleRelease` — lásd `android-native/README.md`.

Ha a felület által mutatott szöveget módosítod, futtasd a `python3 scripts/locales.py` parancsot a repó gyökeréből. Részletek: [CONTRIBUTING.md](../CONTRIBUTING.md).

## MI-ügynököknek és szkripteknek

A VidPilot arra épül, hogy ügynökek vezessék: beépített MCP-kiszolgáló (`concat --mcp` — egy sor a beállításhoz, [docs/MCP.md](MCP.md)), ugyanez az API JSON-RPC-ként, a `concat-cli` pedig felület nélkül hajtja a motort. A repó gyökerében lévő `AGENTS.md` a kötelező kontextus minden itt dolgozó ügynök számára.

## Elismerés és licenc

- A VidPilot szabad szoftver **[AGPL-3.0-or-later](../LICENSE)** licenc alatt.
- A **[Concat](https://github.com/jub0t/Concat)** alapjaira épül — [jub0t](https://github.com/jub0t) szabad, nyílt forráskódú videószerkesztőjére; a VidPilot ennek forkja, saját nevén és saját jelével terjesztve (lásd [TRADEMARK.md](../TRADEMARK.md)). A Concat név és logója a Concat projekté.
- A VidPilot név és jele ennek a projektnek a sajátja: egy lejátszó háromszög, amely egy pilótachevron fölött repül — `assets/brand/vidpilot-mark.svg`.
