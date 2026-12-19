<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask Logo" width="128" height="128" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>クロスプラットフォーム・マルチ指紋・分離プロファイルブラウザスタジオ</strong><br />
  Rust ネイティブデスクトップ GUI · ローカルファースト · ゼロ MITM ネイティブ TLS · ワンクリック高速切替
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja-JP.md"><strong>日本語</strong></a>
</p>

---

## インターフェースプレビュー

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Desktop Preview" width="100%" />
</p>

---

## 主な機能

- **ネイティブデスクトップアプリ（macOS `.app` / Windows `.exe` / Linux）+ システムトレイ**
  - Rust ネイティブ WebView（`tao` + `wry`）による **100% オフライン内蔵 Stitch 3カラム Master-Detail ワークスペース**。KPI テレメトリバー、クイック切替サイドバー、起動中セッションドック、右側 **`392px` プロファイル指紋インスペクター**（`Fingerprint` / `Network` / `Tools`）、および OS ネイティブシステムトレイを搭載。
  - デフォルト言語は **English (`en-US`)**、右上の切替メニューから **日本語 (`ja-JP`)**・**简体中文 (`zh-CN`)** へリアルタイム切替可能。
- **全次元指紋インスペクター・6 タブ詳細エディタ・正確なロケール起動**
  - カードをクリックするだけで右側のインスペクターに OS/UA/Client Hints、解像度・利用可能領域・DPR、GPU、Seed、WebGPU/Canvas/Audio、Fonts/Host CJK、プロキシ経路を即時表示。
  - 新規作成・編集ともに 6 タブエディタから `preset_pool` / `BrowserForge` / `fpgen` で生成した全属性を微調整可能。macOS の `-AppleLanguages` および Chromium `Preferences` 同期により `ja-JP` 等のブラウザ表示言語も確実に反映されます。
  - 設定画面には Chromium 自動検出・ダウンロード案内リンクを、L2 自動化画面には `Patchright` / `nodriver` / `Zendriver` / `CDP` の公式リファレンスを内蔵。
- **ゼロ MITM 透明認証プロキシブリッジ & 出口 IP 事前検証**
  - `127.0.0.1` の非同期プロキシブリッジが認証付き **HTTP / HTTPS / SOCKS5（リモート DNS）** を透過中継。TLS 復号（MITM）を一切行わず Chromium ネイティブ BoringSSL TLS（JA3/JA4）と HTTP/2 指紋をそのまま保持します。
  - 起動前の出口 IP 検証で IANA タイムゾーン（Windows は `--timezone` ICU パッチ対応）、言語、位置情報、WebRTC 出口 IP を自動整合。
- **内蔵翻訳拡張 & デフォルト純手動分離モード**
  - 軽量 Manifest V3 翻訳拡張をデフォルト搭載。L2 自動化（`Patchright` / `nodriver` / `Zendriver`）はデフォルト無効で、`--remote-debugging-port` を一切付与せずクリーンに分離起動します。
- **完全ローカル保存・バックアップ・ローカル API**
  - ZIP バックアップ入出力、Cookie-Editor JSON / Netscape `cookies.txt` 双方向変換、および `127.0.0.1:17980` 限定の L1 REST API を提供。

---

## ダウンロード & ビルド

各プラットフォーム向けのビルド済みデスクトップアプリは **[Releases](https://github.com/tim-today/KuroMask/releases)** からダウンロードできます（`v*` タグのプッシュ時に GitHub Actions で自動ビルドされます）。

```bash
cargo test
cargo build --release
```
