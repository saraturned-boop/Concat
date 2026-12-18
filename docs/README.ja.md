<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">ショート動画も長編動画も、全自動で仕上げるスタジオ。</h3>

<p align="center">VidPilot は素材を自力で「公開できる完成品」に変えます：解析し、見せ場を選び、カットし、字幕を付け、スタイルを整え、書き出す — 公開用のタイトル・説明・キーワード付きで。Rust 製エンジン 1 個、アプリは 2 つ：<b>Windows</b> と <b>Android</b>。</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=%E3%83%93%E3%83%AB%E3%83%89&labelColor=000000" alt="ビルド状態" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="ライセンス: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/%E3%83%97%E3%83%A9%E3%83%83%E3%83%88%E3%83%95%E3%82%A9%E3%83%BC%E3%83%A0-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="プラットフォーム: Windows と Android" />
</p>

> **他の言語：** 27 言語の一覧は[英語版](../README.md)にあります。

## VidPilot の用途

- **Shorts、Reels、TikTok — 長い素材から自動で制作。** エンジンが自ら素材を見ます：発話を文字起こしし、最も強い場面を見つけ、自動リフレーミングで顔をフレーム内に保ち、間やフィラー語をカットし、曲のビートに合わせて編集することもできます。
- **長編動画も自動で完成。** 同じひとつの流れが完全な動画を生み出します：カット、字幕、ルック、書き出し — 最大 4K 60。
- **完成動画に公開パッケージが付属。** 生成されたタイトル・説明・キーワードが完成ファイルと一緒に出ていきます。

> [!NOTE]
> **プロジェクトの現在地：** これらすべての土台にあるエンジンと解析パイプラインは既に整っています（*状況* を参照）。ワンクリックでの一括実行と、公開用メタデータの自動生成は活発に開発中 — それがこのプロジェクトのロードマップであり、ここでのすべての変更が向かう方向です。

## ハイライト

- 🚫 **透かしなし。アカウント不要。アップロードなし。** 素材がディスクを出ることはありません：AI 込みで全部、あなたのマシン上でオフライン動作。
- 🤖 **自分で編集するエンジン。** 場面を見つけ、人物を追跡してフレーミングし、間とフィラーを切り取り、ビートを追う — ワンクリックでそれらをつないで完成動画に（両アプリで開発中）。
- 💬 **自動字幕。** 話している言語で、スタイル付きでタイムラインに載り、単語ごとのハイライト付き。
- 🗣️ **音声合成とボイスクローン** はローカルで。ノイズ分離と音声クリーンアップで声を取り出すことも。
- 🧍 **背景除去、クロマキー、マスク。** 人物や物体をデバイス上で切り抜きます。
- ✨ **100 以上のエフェクト・フィルター・トランジション、25 種の効果音**、カーブエディタ付きキーフレーム、速度ランプと速度カーブ。
- ✂️ **フレーム単位の正確なカット。** マルチトラック、複数タイムライン、リップル、マグネティックタイムライン、編集ごとに取り消し可能。
- 📤 **書き出し：** H.264、HEVC、AV1 — マシン自身のエンコーダーで、最大 4K 60 10 ビット。
- 🤝 **端から端までスクリプト可能。** 内蔵 MCP サーバー（`concat --mcp`、[docs/MCP.md](MCP.md)）で Claude などの AI エージェントがプロジェクトを直接編集できます。JSON-RPC API と CLI も。

## 状況

| 完了 | 作業中 |
| --- | --- |
| Rust 製エンジン 1 個、リリース済みアプリ 2 つ（Windows、Android）— フルエディター + 自動解析パイプライン（文字起こし、場面検出、人物/リフレーム、ビート、間、フィラー） | 両 UI でのワンクリック制作フロー |
| 自動化の接点：MCP サーバー、JSON-RPC API、CLI、プロジェクトテンプレート | タイトル・説明・キーワードの自動生成 |
| 27 言語、ローカルファースト、オフライン AI モデル | 公開パッケージ / アップロード支援 |

## ソースからビルド

Rust 1.95 以降（`src/Cargo.toml` の `rust-version` を参照）、FFmpeg 7+ の開発ライブラリ、cmake、C++ コンパイラが必要です。

```sh
cd src
cargo run -p concat          # アプリのウィンドウ
cargo test                    # テスト一式
```

Android 向け：エンジンは `scripts/ffmpeg-mobile.sh`、`scripts/sherpa-mobile.sh`、`scripts/android-libs.sh` でクロスビルドし、続いて `android-native/build-rust.sh` と `./gradlew assembleRelease` — 詳細は `android-native/README.md`。

UI に表示されるテキストを変更したら、リポジトリのルートから `python3 scripts/locales.py` を実行してください。詳細は [CONTRIBUTING.md](../CONTRIBUTING.md)。

## AI エージェントとスクリプトのために

VidPilot はエージェントに操られるために作られています：内蔵 MCP サーバー（`concat --mcp` — 導入は 1 行、[docs/MCP.md](MCP.md)）、同じ API を JSON-RPC として提供、そして `concat-cli` がヘッドレスでエンジンを駆動します。リポジトリのルートにある `AGENTS.md` は、このリポジトリで作業するすべてのエージェントに対する拘束力のあるコンテキストです。

## クレジットとライセンス

- VidPilot は **[AGPL-3.0-or-later](../LICENSE)** の自由ソフトウェアです。
- **[Concat](https://github.com/jub0t/Concat)** — [jub0t](https://github.com/jub0t) 作の自由・オープンソースの動画エディタ — を土台に構築されています。VidPilot はそのフォークで、独自の名前とマークで配布されています（[TRADEMARK.md](../TRADEMARK.md) を参照）。Concat の名称とロゴは Concat プロジェクトに帰属します。
- VidPilot の名称とマークはこのプロジェクトのものです：パイロットのシェブロンを飛ぶ再生三角形 — `assets/brand/vidpilot-mark.svg`。
