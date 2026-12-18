<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">自动生成 Shorts 与长视频的全自动工作室。</h3>

<p align="center">VidPilot 自主把素材变成可直接发布的成品视频：分析、挑选高光、剪辑、加字幕、调风格、导出——并附上用于发布的标题、简介与关键词。一个 Rust 引擎，两个应用：<b>Windows</b> 与 <b>Android</b>。</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=%E6%9E%84%E5%BB%BA&labelColor=000000" alt="构建状态" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="许可证：AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="平台：Windows 与 Android" />
</p>

> **其他语言：** 全部 27 种语言的列表见[英文版](../README.md)。

## VidPilot 的用途

- **Shorts、Reels、TikTok——从你的长素材自动生成。** 引擎自己看素材：转写说过的内容，找出最有力的片段，用自动重新取景让每张脸都在画面里，剪掉停顿和口头语，还能让剪辑贴合歌曲节拍。
- **长视频，自动完成。** 同一条流水线产出完整成片：剪辑、字幕、风格、导出——最高 4K 60。
- **每个视频都带发布包。** 自动生成的标题、简介与关键词随成片一起输出。

> [!NOTE]
> **项目现状：** 承载这一切的引擎与分析流水线已经就位（见“状态”）；一键编排与发布元数据自动生成正在积极开发中——这是本项目的路线图，也是这里每一处改动所服务的方向。

## 亮点

- 🚫 **无水印。无账号。无上传。** 素材永远不会离开你的硬盘：包括 AI 在内的一切都在你的机器上离线运行。
- 🤖 **会自己剪辑的引擎。** 找到片段、追踪人物并重新取景、剪除停顿与口头语、贴合节拍——一键把这一切串成成片（两个应用均在开发中）。
- 💬 **自动字幕。** 用你说话的语言，带样式上时间线，逐词高亮。
- 🗣️ **语音合成与声音克隆** 本地完成；也可通过人声隔离与降噪把人声从杂音里提取出来。
- 🧍 **背景移除、色度键、遮罩**——人物与物体在设备上为你自动抠出。
- ✨ **100+ 特效、滤镜与转场，25 种音效**，带曲线编辑器的关键帧、变速斜坡与速度曲线。
- ✂️ **精确到帧的剪辑：** 多轨道、多时间线、波纹剪辑、磁性时间线、每一步都可撤销。
- 📤 **导出：** H.264、HEVC、AV1，用你机器自己的编码器，最高 4K 60 10-bit。
- 🤝 **从头到尾可脚本化：** 内置 MCP 服务器（`concat --mcp`，[docs/MCP.md](MCP.md)）让 Claude 等 AI 代理直接编辑项目，另有 JSON-RPC API 与命令行。

## 状态

| 已完成 | 进行中 |
| --- | --- |
| 一个 Rust 引擎，两个已发布应用（Windows、Android）——完整编辑器 + 自动分析流水线（转写、高光、人物/重新取景、节拍、停顿、口头语） | 两个界面上的单击出片流程 |
| 自动化接口：MCP 服务器、JSON-RPC API、命令行、项目模板 | 自动生成标题、简介与关键词 |
| 27 种语言、本地优先、离线 AI 模型 | 发布包 / 上传辅助 |

## 从源码构建

需要 Rust 1.95 或更新（见 `src/Cargo.toml` 中的 `rust-version`）、FFmpeg 7+ 开发库、cmake 和 C++ 编译器。

```sh
cd src
cargo run -p concat          # 应用窗口
cargo test                    # 测试套件
```

Android 端：引擎用 `scripts/ffmpeg-mobile.sh`、`scripts/sherpa-mobile.sh` 与 `scripts/android-libs.sh` 交叉构建，然后执行 `android-native/build-rust.sh` 与 `./gradlew assembleRelease`——见 `android-native/README.md`。

如果改动了界面显示的文本，请在仓库根目录运行 `python3 scripts/locales.py`。完整说明见 [CONTRIBUTING.md](../CONTRIBUTING.md)。

## 面向 AI 代理与脚本

VidPilot 为代理驱动而生：内置 MCP 服务器（`concat --mcp`——一行即可启用，[docs/MCP.md](MCP.md)），同一套 API 也以 JSON-RPC 提供，`concat-cli` 可无界面驱动引擎。仓库根目录的 `AGENTS.md` 是任何在此仓库工作的代理的约束性上下文。

## 鸣谢与许可

- VidPilot 是 **[AGPL-3.0-or-later](../LICENSE)** 下的自由软件。
- 它构建于 **[Concat](https://github.com/jub0t/Concat)** 之上——[jub0t](https://github.com/jub0t) 打造的自由开源视频编辑器；VidPilot 是其分支，以自己的名称与标志发布（见 [TRADEMARK.md](../TRADEMARK.md)）。Concat 名称与图标归 Concat 项目所有。
- VidPilot 名称与标志属于本项目：一枚飞行在飞行员翼徽之上的播放三角，位于 `assets/brand/vidpilot-mark.svg`。
