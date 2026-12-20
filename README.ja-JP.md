<p align="center">
  <img src="assets/icons/app_icon.png" alt="KuroMask" width="88" height="88" />
</p>

<h1 align="center">KuroMask</h1>

<p align="center">
  <strong>ローカルファーストのマルチ指紋・分離プロファイルブラウザスタジオ</strong><br />
  厳格な環境分離 · ゼロ MITM ネイティブ TLS · 即時ワークスペース切替
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja-JP.md"><strong>日本語</strong></a>
</p>

<p align="center">
  <a href="https://github.com/tim-today/KuroMask/releases"><img src="https://img.shields.io/github/v/release/tim-today/KuroMask?color=6960fc&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-918fa1" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Studio Preview" width="100%" />
</p>

---

## 主な機能

- **完全分離されたマルチプロファイル**: 各プロファイルに独立した `--user-data-dir`、決定論的指紋シード、Cookie を割り当て、並行起動やグループ切替をスムーズに行えます。
- **全次元指紋インスペクター＆エディタ**: OS・UA・Client Hints・CPU/メモリ・画面解像度/DPR・WebGL/WebGPU・Canvas・Audio・フォント・言語・タイムゾーン・位置情報・WebRTC を一覧表示・詳細編集可能。実機プリセットおよび `BrowserForge` / `fpgen` 連携と整合性チェックを搭載。
- **ゼロ MITM 認証プロキシブリッジ**: 認証付き **HTTP / HTTPS / SOCKS5**（リモート DNS 対応）をローカル透過中継。TLS 復号を行わず Chromium ネイティブの TLS / HTTP/2 指紋をそのまま維持します。
- **出口 IP・タイムゾーン・言語の自動整合**: 出口 IP 事前チェックでタイムゾーン・位置情報・WebRTC IP を自動整合し、`ja-JP` / `en-US` / `zh-CN` 等のブラウザ表示言語も確実に反映します。
- **完全ローカル保存＆バックアップ**: すべてのデータはローカル完結。ZIP バックアップ入出力、Cookie-Editor JSON / Netscape 形式の相互変換、内蔵翻訳拡張、およびオンデマンド自動化（`Patchright` / `nodriver` / `Zendriver`、デフォルト無効）に対応。
- **多言語ネイティブデスクトップアプリ**: macOS / Windows / Linux に対応し、UI 言語を **English**・**简体中文**・**日本語** 間でリアルタイム切替可能。

---

## 整合性チェックマトリクス（`R01`~`R16`）

作成・編集・起動前に 16 項目の整合性ルールを自動検証し、**`BLOCK`** 違反がある場合は矛盾した環境での起動を防止します：

| ルール | 検証項目 | コア条件 | レベル |
| :--- | :--- | :--- | :--- |
| `R01` | OS / UA / プラットフォーム | `target_os`・`user_agent`・`navigator.platform`・`Sec-CH-UA-Platform` の整合性 | `BLOCK` |
| `R02` | Client Hints バージョン | `brands` / `full_version_list` のメジャー番号と UA の一致および `mobile = false` | `BLOCK` |
| `R03` | CPU / GPU スタック | macOS での Direct3D や Windows での Apple Metal を禁止 | `BLOCK` |
| `R04` | WebGL ↔ WebGPU | 有効な WebGPU ベンダーおよびバックエンドと WebGL レンダラーの一致 | `BLOCK` |
| `R05` | ハードウェア境界 | `device_memory ∈ {0.25,0.5,1,2,4,8}`、macOS デスクトップの `max_touch_points = 0` | `BLOCK` |
| `R06` | 画面・ウィンドウ幾何 | `avail` および初期ウィンドウサイズが画面解像度の範囲内に収まること | `BLOCK` |
| `R07` | スケール倍率 (DPR) | macOS 上での非典型的な Windows DPR（`1.25`/`1.5`/`1.75`）を警告 | `WARN` |
| `R08` | Seed 一意性 & Worker 同期 | `fingerprint_seed` の一意性および Canvas ノイズの Worker / iframe 同期 | `BLOCK` |
| `R09` | フォント & ホスト CJK | 対象 OS フォントパック整合とホスト CJK フォールバック保持（文字化け防止） | `BLOCK` |
| `R10` | プロキシ & Zero-MITM | `tls_mitm_forbidden = true`、プロキシ有効時のリモート DNS とローカル認証ブリッジ必須 | `BLOCK` |
| `R11` | 出口 IP ↔ タイムゾーン | 出口 IP の国情報と設定 IANA タイムゾーンの整合性 | `BLOCK` |
| `R12` | Windows ICU タイムゾーン | Windows では `TZ` 環境変数のみに依存せず `--timezone` ICU 制御を必須化 | `BLOCK` |
| `R13` | WebRTC リーク防止 | プロキシ利用時は `disable_non_proxied_udp` / `proxy_only` と ICE 公開 IP 整合を強制 | `BLOCK` |
| `R14` | 純手動モード保護 | `automation.enabled = false` 時に `--remote-debugging-*` 等を一切禁止 | `BLOCK` |
| `R15` | 拡張機能プローブ対策 | 組み込み拡張に対する `chrome-extension://` 探测ブロック | `BLOCK`/`WARN` |
| `R16` | 一般度スコア | 極端に希少な組み合わせ（`< 0.15`）をブロック、`0.35` 未満を警告 | `BLOCK`/`WARN` |

---

## ダウンロード

ビルド済みパッケージは **[Releases](https://github.com/tim-today/KuroMask/releases)** から入手できます：

| OS | アーキテクチャ | パッケージ |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **動作要件**: ローカルに Chromium または Google Chrome が必要です（設定画面から自動検出またはパス指定可能）。  
> **macOS 補足**: 初回起動時に Gatekeeper の警告が出た場合は `xattr -cr /Applications/KuroMask.app` を実行してください。

---

## ソースからビルド

**Rust 1.90+** が必要です（Linux では `libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libayatana-appindicator3-dev` も必要）。

```bash
cargo test
cargo build --release
./target/release/kuromask
```

---

## ライセンス

[MIT](LICENSE)
