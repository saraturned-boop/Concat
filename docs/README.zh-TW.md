<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">自動產生 Shorts 與長影片的全自動工作室。</h3>

<p align="center">VidPilot 自主把素材變成可直接發布的成品影片：分析、挑選亮點、剪輯、加字幕、調風格、匯出——並附上用於發布的標題、簡介與關鍵字。一個 Rust 引擎，兩個應用：<b>Windows</b> 與 <b>Android</b>。</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=%E5%BB%BA%E7%BD%AE&labelColor=000000" alt="建置狀態" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/%E6%8E%88%E6%AC%8A%E6%A2%9D%E6%AC%BE-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="授權條款：AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="平台：Windows 與 Android" />
</p>

> **其他語言：** 全部 27 種語言的列表見[英文版](../README.md)。

## VidPilot 的用途

- **Shorts、Reels、TikTok——從你的長素材自動產生。** 引擎自己看素材：轉寫說過的內容，找出最有力的片段，用自動重新取景讓每張臉都在畫面裡，剪掉停頓與口頭禪，還能讓剪輯貼合歌曲節拍。
- **長影片，自動完成。** 同一條流程產出完整成片：剪輯、字幕、風格、匯出——最高 4K 60。
- **每支影片都帶發布包。** 自動產生的標題、簡介與關鍵字隨成片一起輸出。

> [!NOTE]
> **專案現況：** 承載這一切的引擎與分析管線已經就位（見「狀態」）；一鍵編排與發布中繼資料自動產生正在積極開發中——這是本專案的路線圖，也是這裡每一處變更所服務的方向。

## 亮點

- 🚫 **無浮水印。無帳號。無上傳。** 素材永遠不會離開你的硬碟：包括 AI 在內的一切都在你的機器上離線執行。
- 🤖 **會自己剪輯的引擎。** 找到片段、追蹤人物並重新取景、剪除停頓與口頭禪、貼合節拍——一鍵把這一切串成成片（兩個應用均在開發中）。
- 💬 **自動字幕。** 用你說話的語言，帶樣式上時間軸，逐詞高亮。
- 🗣️ **語音合成與聲音複製** 本機完成；也可透過人聲隔離與降噪把人聲從雜音裡抽出來。
- 🧍 **背景移除、色鍵、遮罩**——人物與物件在裝置上為你自動去背。
- ✨ **100+ 特效、濾鏡與轉場，25 種音效**，帶曲線編輯器的關鍵影格、變速斜坡與速度曲線。
- ✂️ **精確到影格的剪輯：** 多軌、多時間軸、波紋剪輯、磁性時間軸、每一步都可復原。
- 📤 **匯出：** H.264、HEVC、AV1，用你機器自己的編碼器，最高 4K 60 10-bit。
- 🤝 **從頭到尾可腳本化：** 內建 MCP 伺服器（`concat --mcp`，[docs/MCP.md](MCP.md)）讓 Claude 等 AI 代理直接編輯專案，另有 JSON-RPC API 與命令列。

## 狀態

| 已完成 | 進行中 |
| --- | --- |
| 一個 Rust 引擎，兩個已發布應用（Windows、Android）——完整編輯器 + 自動分析管線（轉寫、亮點、人物/重新取景、節拍、停頓、口頭禪） | 兩個介面上的單鍵出片流程 |
| 自動化介面：MCP 伺服器、JSON-RPC API、命令列、專案範本 | 自動產生標題、簡介與關鍵字 |
| 27 種語言、本機優先、離線 AI 模型 | 發布包 / 上傳輔助 |

## 從原始碼建置

需要 Rust 1.95 或更新（見 `src/Cargo.toml` 中的 `rust-version`）、FFmpeg 7+ 開發函式庫、cmake 與 C++ 編譯器。

```sh
cd src
cargo run -p concat          # 應用程式視窗
cargo test                    # 測試套件
```

Android 端：引擎以 `scripts/ffmpeg-mobile.sh`、`scripts/sherpa-mobile.sh` 與 `scripts/android-libs.sh` 交叉建置，然後執行 `android-native/build-rust.sh` 與 `./gradlew assembleRelease`——見 `android-native/README.md`。

若變更了介面顯示的文字，請在儲存庫根目錄執行 `python3 scripts/locales.py`。完整說明見 [CONTRIBUTING.md](../CONTRIBUTING.md)。

## 面向 AI 代理與腳本

VidPilot 為代理驅動而生：內建 MCP 伺服器（`concat --mcp`——一行即可啟用，[docs/MCP.md](MCP.md)），同一套 API 也以 JSON-RPC 提供，`concat-cli` 可無介面驅動引擎。儲存庫根目錄的 `AGENTS.md` 是任何在此儲存庫工作的代理的約束性上下文。

## 銘謝與授權

- VidPilot 是 **[AGPL-3.0-or-later](../LICENSE)** 下的自由軟體。
- 它建構於 **[Concat](https://github.com/jub0t/Concat)** 之上——[jub0t](https://github.com/jub0t) 打造的自由開源影片編輯器；VidPilot 是其分支，以自己的名稱與標誌發布（見 [TRADEMARK.md](../TRADEMARK.md)）。Concat 名稱與圖示歸 Concat 專案所有。
- VidPilot 名稱與標誌屬於本專案：一枚飛行在飛行員翼徽之上的播放三角形，位於 `assets/brand/vidpilot-mark.svg`。
