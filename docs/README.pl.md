<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Zautomatyzowane studio do Shortsów i długich filmów.</h3>

<p align="center">VidPilot sam zamienia materiał w gotowy do publikacji film: analizuje, wybiera momenty, tnie, dodaje napisy, stylizuje, eksportuje — z tytułem, opisem i słowami kluczowymi do publikacji. Jeden silnik w Ruście, dwie aplikacje: <b>Windows</b> i <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Kompilacja&labelColor=000000" alt="Status kompilacji" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licencja-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licencja: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platformy-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platformy: Windows i Android" />
</p>

> **Pozostałe języki:** lista wszystkich 27 języków jest w [wersji angielskiej](../README.md).

## Do czego służy VidPilot

- **Shortsy, Reelsy, TikToki — z twojego długiego materiału.** Silnik sam ogląda materiał: transkrybuje wypowiedziane słowa, znajduje najmocniejsze momenty, utrzymuje każdą twarz w kadrze dzięki automatycznemu przekadrowaniu, wycina pauzy i wypełniacze, a montaż może ułożyć do rytmu piosenki.
- **Długi film, gotowy automatycznie.** Ten sam przepływ daje kompletny film: cięcie, napisy, wygląd, eksport — do 4K 60.
- **Pakiet gotowy do publikacji przy każdym filmie.** Wygenerowany tytuł, opis i słowa kluczowe wychodzą razem z gotowym plikiem.

> [!NOTE]
> **Na jakim etapie jest projekt:** silnik i potok analizy pod tym wszystkim stoją już na miejscu (patrz *Status*); orkiestracja jednym kliknięciem i automatycznie generowane metadane publikacji są w aktywnym rozwoju — to jest mapa drogowa tego projektu i kierunek, któremu służy każda zmiana tutaj.

## Najważniejsze zalety

- 🚫 **Bez znaków wodnych. Bez konta. Bez wysyłania.** Twój materiał nigdy nie opuszcza twojego dysku: wszystko działa na twojej maszynie, offline, w tym AI.
- 🤖 **Silnik, który montuje sam.** Momenty znalezione, osoby wyśledzone i wykadrowane, pauzy i wypełniacze wycięte, bity wyłapane — jedno kliknięcie spina to w gotowy film (w rozwoju w obu aplikacjach).
- 💬 **Automatyczne napisy** w języku, którym mówisz, wystylizowane i na osi czasu, z podświetlaniem słowo po słowie.
- 🗣️ **Synteza mowy i klonowanie głosu** lokalnie, albo głos wyciągnięty z szumu przez izolację i czyszczenie dźwięku.
- 🧍 **Usuwanie tła, chroma key, maski** — osoby i obiekty wycinane za ciebie, na urządzeniu.
- ✨ **Ponad 100 efektów, filtrów i przejść oraz 25 efektów dźwiękowych**, klatki kluczowe z edytorem krzywych, rampy i krzywe prędkości.
- ✂️ **Cięcie co do klatki:** wielościeżkowość, wiele osi czasu, ripple, magnetyczna oś czasu, cofanie przy każdej edycji.
- 📤 **Eksport:** H.264, HEVC, AV1 na natywnych koderach twojej maszyny, do 4K 60 10-bit.
- 🤝 **Skryptowalny od początku do końca:** wbudowany serwer MCP (`concat --mcp`, [docs/MCP.md](MCP.md)) pozwala Claude i innym agentom AI montować projekty bezpośrednio, do tego API JSON-RPC i CLI.

## Status

| Zrobione | W toku |
| --- | --- |
| Jeden silnik w Ruście, dwie wydane aplikacje (Windows, Android) — pełny edytor + potok automatycznej analizy (transkrypcja, momenty, osoby/przekadrowanie, bity, pauzy, wypełniacze) | Przepływ produkcji jednym kliknięciem w obu interfejsach |
| Powierzchnie automatyzacji: serwer MCP, API JSON-RPC, CLI, szablony projektów | Automatycznie generowany tytuł, opis i słowa kluczowe |
| 27 języków, lokalnie najpierw, modele AI offline | Pakiet publikacji / pomoc przy wysyłaniu |

## Budowa ze źródeł

Potrzebujesz Rust 1.95 lub nowszego (patrz `rust-version` w `src/Cargo.toml`), bibliotek deweloperskich FFmpeg 7+, cmake i kompilatora C++.

```sh
cd src
cargo run -p concat          # okno aplikacji
cargo test                    # zestaw testów
```

Na Androida: silnik jest kompilowany krzyżowo przez `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` i `scripts/android-libs.sh`, potem `android-native/build-rust.sh` i `./gradlew assembleRelease` — patrz `android-native/README.md`.

Jeśli zmieniasz tekst pokazywany w interfejsie, uruchom `python3 scripts/locales.py` z katalogu głównego repozytorium. Pełne szczegóły: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Dla agentów AI i skryptów

VidPilot jest zbudowany, by sterowały nim agenty: wbudowany serwer MCP (`concat --mcp` — jedna linijka konfiguracji, [docs/MCP.md](MCP.md)), to samo API serwowane jako JSON-RPC, a `concat-cli` napędza silnik bez interfejsu. `AGENTS.md` w katalogu głównym repozytorium jest wiążącym kontekstem dla każdego agenta pracującego w tym repozytorium.

## Zasługi i licencja

- VidPilot jest wolnym oprogramowaniem na licencji **[AGPL-3.0-or-later](../LICENSE)**.
- Powstał na bazie **[Concat](https://github.com/jub0t/Concat)**, wolnego edytora wideo open source autorstwa [jub0t](https://github.com/jub0t) — VidPilot jest jego forkiem, rozprowadzanym pod własną nazwą i własnym znakiem (patrz [TRADEMARK.md](../TRADEMARK.md)). Nazwa Concat i jego logo należą do projektu Concat.
- Nazwa i znak VidPilot należą do tego projektu: trójkąt odtwarzania unoszący się nad szewronem pilota, w `assets/brand/vidpilot-mark.svg`.
