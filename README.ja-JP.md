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
  <a href="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml"><img src="https://github.com/tim-today/KuroMask/actions/workflows/ci.yml/badge.svg" alt="CI Status" /></a>
  <a href="https://github.com/tim-today/KuroMask/releases"><img src="https://img.shields.io/github/v/release/tim-today/KuroMask?color=6960fc&label=Release" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="AGENTS.md"><img src="https://img.shields.io/badge/AI%20Agents-AGENTS.md-8b5cf6" alt="AI Agent ガイド" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Non--Commercial-f59e0b" alt="PolyForm Noncommercial 1.0.0" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Studio Preview" width="100%" />
</p>

---

## 主な機能

- **完全分離されたマルチプロファイル＆タブ自動復元**: 各プロファイルに独立した `--user-data-dir`、決定論的指紋シード、Cookie を割り当て。終了時に開いていたタブを記憶し、次回起動時に自動で復元します。
- **マルチバージョン C++ 指紋カーネルライブラリ（`fingerprint-chromium`・デフォルト推奨）**: 設定画面の**カーネルライブラリ**から複数の実 Chromium メジャーバージョン（`152` / `150` / `148` / `144` / `142` / `139` およびカスタムローカルビルド）をリアルタイム進捗バー付きで共存導入・管理可能。環境ごとに特定バージョンを割り当てたり、導入済みバージョン間で**自動ローテーション**することで、**ブラウザバージョン・TLS/JA4・HTTP/2・V8/WebAPI 特性・Canvas/WebGL/Audio・実機整合ハードウェア**を Version Lie ゼロ・`--load-extension` ゼロ・JS フックゼロで完全分離します（ダウングレード防止保護付き）。**公式 Google Chrome**（**指紋差なし・Cookie / ストレージ / IP 隔離のみ**）にも対応。
- **ゼロ MITM プロキシブリッジ＆疎通テスト**: 認証付き **HTTPS (TLS) / HTTP / SOCKS5** と **SSH トンネル**をリモート DNS 付きで透過中継し、フォーム内の **テスト** ボタンで即時検証可能。TLS 復号を行わずネイティブ TLS / HTTP/2 指紋を維持します。
- **純 Rust SSH トンネル＆ワンクリック遠隔プロキシウィザード**: 外部 `ssh` 不要の純 Rust SSH2 トンネルに加え、**3 ステップ SSH プロキシウィザード**を内蔵。サーバー上の既存プロキシ自動検出・ワンクリック再利用（重複構築防止）、空き TCP ポート自動検出、**HTTPS (`http+tls`) / SOCKS5** プロキシの自動構築（GOST v3 + SOCKS5 のみ Python で代替可能 + `systemd`）とワンクリック削除に対応します。
- **起動前の自動出口 IP 事前チェック＆タイムゾーン・位置情報整合**: 起動時に毎回自動で出口 IP チェックを実行し、最新の結果でタイムゾーン・位置情報・WebRTC IP・言語を整合してからブラウザを起動します（古い設定の残留による不一致を防止）。
- **一括操作＆別マシンへの完全移行**: 複数選択による**プロキシ一括設定**・**一括削除**（起動中環境を自動停止後に削除）・**一括バンドル ZIP 出力・復元**（設定・Cookie・ログイン状態・保存タブごと移行可能）に対応。内蔵翻訳拡張やオンデマンド自動化（`Patchright` / `nodriver` / `Zendriver`、デフォルト無効）も備えています。
- **高密度デスクトップ UI・モバイル最適化＆Android 版対応**: macOS / Windows / Linux に加え、**Android APK**（Rust JNI 制御面 + 分離 WebView コンテナ + `VpnService`）とスマホ向けレスポンシブ UI に対応。省スペース折りたたみ式サイドバー・**概要 (About)** モーダル・**GitHub 最新リリース自動検知**を備え、**English**・**简体中文**・**日本語** をリアルタイム切替できます。

---

## マルチバージョン C++ 指紋カーネルライブラリ

単一バージョンによる同一化を避け、Version Lie を起こさずに複数の実 C++ パッチ済み Chromium エンジンを共存運用できます：

| 機能 | 仕組み | 防関連メリット |
| :--- | :--- | :--- |
| **ローカル / オンライン一覧 / カスタム切替** | 「**ローカル導入済み**」「**オンライン一覧**（GitHub Releases から最新一覧・サイズ・互換性を取得しワンクリックで進捗バー付き DL）」「**ローカル追加**（バイナリからバージョン自動認識）」の 3 タブで直感管理 | バージョン番号を手入力せず一覧から選んで即導入でき、TLS/JA4・HTTP/2・V8 特性を実エンジン単位で分離 |
| **環境別バインド＆自動ローテーション** | 新規作成時に特定バージョンを指定、または「自動ローテーション」で導入済みバージョンへ均等配分 | 全プロファイルが同一メジャーバージョンに集中するリスクを解消 |
| **実機ハードウェア整合＆ダウングレード保護** | 実在する Apple Silicon GPU・コア数・安定 OS バージョンを整合生成し、既存データのある環境でのダウングレードを自動ブロック | PixelScan の `Masking detected` を回避しつつ Cookie DB の破損を防止 |

---

## SSH トンネル＆ワンクリック遠隔プロキシウィザード

任意の Linux SSH サーバーを手作業なしで安全な出口ノードとして活用できます：

| 機能 | 仕組み | 主な用途 |
| :--- | :--- | :--- |
| **ネイティブ SSH トンネル (`ssh`)** | 純 Rust `russh` (`ring`) による SSH2 `direct-tcpip` トンネル（パスワード・PAM・OpenSSH/PEM 秘密鍵・リモート DNS 対応、外部 CLI 不要） | サーバー構成を変更せず即座に SSH 経由で通信分離 |
| **既存プロキシ検出＆再利用** | KuroMask 管理プロキシ（認証情報自動抽出）や既存プロキシ（`squid` / `3proxy` / `tinyproxy` / `danted` / `microsocks` / `gost` / `glider`）を検出し、重複作成を防止 | 既存サーバーのプロキシを複数プロファイルで安全に再利用 |
| **3 ステップ自動構築ウィザード** | 未使用 TCP ポートを 5 件自動検出し、**GOST v3**（SOCKS5 のみ Python 3 で代替可能）＋ 20 桁ランダム認証＋ `systemd` ＋ファイアウォール開放を自動実行してフォームへ反映 | **TLS 暗号化 HTTPS (`http+tls`)** / SOCKS5 プロキシを高速構築 |
| **ワンクリック削除＆ロールバック** | 単一ポートまたは全プロキシの停止・削除・ファイアウォールルール回収をワンクリック実行 | サーバーをクリーンな状態へ即時復元 |

ウィザードの既定は **HTTPS（GOST `http+tls`）** です。既存の HTTPS を再利用するか、HTTP を残したまま別ポートに HTTPS を追加できます。GOST が利用できない場合は構築を停止します。出口 IP を確認後、設定を反映して保存し、起動中のブラウザーを再起動してください。

SSH 接続前に信頼できる経路でホスト鍵を検証し、`~/.ssh/known_hosts` に登録してください。HTTPS プロキシは通常、公開 CA とホスト名または IP を検証します。自己署名の GOST では検証済み SSH 経由で証明書の SHA-256 を取得します。旧設定からの移行時や証明書の変更後は、再検出して保存してください。

ネットワーク画面には保存した設定、起動時の情報、出口の検査結果を区別して表示します。Google の接続テストは稼働中のローカルプロキシを使用します。旧データのディレクトリは単一の環境のみが使用できます。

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

## 主要な第三者指紋・アンチボット評価結果

KuroMask デフォルトの **C++ 指紋カーネル（`fingerprint-chromium`）** を用い、代表的な 6 つのブラウザ指紋・アンチボット検査サイトで実機検証を実施しました：

<p align="center">
  <img src="https://img.shields.io/badge/Pixelscan-Consistent%20%7C%20No%20Masking-10b981?style=for-the-badge" alt="Pixelscan Consistent" />
  <img src="https://img.shields.io/badge/BrowserScan-100%25%20Authenticity-10b981?style=for-the-badge" alt="BrowserScan 100%" />
  <img src="https://img.shields.io/badge/BrowserCheak-100%20%2F%20100-10b981?style=for-the-badge" alt="BrowserCheak 100/100" />
  <img src="https://img.shields.io/badge/BrowserInsight-No%20Masking-10b981?style=for-the-badge" alt="BrowserInsight Safe" />
  <img src="https://img.shields.io/badge/Cloudflare%20Turnstile-Silent%20PASS-f97316?style=for-the-badge" alt="Cloudflare Turnstile PASS" />
  <img src="https://img.shields.io/badge/FingerprintJS%20v3%2B-Isolated-6960fc?style=for-the-badge" alt="FingerprintJS Isolated" />
</p>

| 評価プラットフォーム | 主な検査項目 | 実機テスト結果 |
| :--- | :--- | :--- |
| <img src="assets/icons/benchmarks/pixelscan.svg" width="20" height="20" align="absmiddle" /> **[Pixelscan](https://pixelscan.net)** | 多層指紋マスキング検出・Canvas / WebGL / Audio / フォント整合性・プロキシおよび自動化挙動判定 | ![PASS](https://img.shields.io/badge/Consistent-No%20Masking%20Detected-10b981) · プロキシ未検出 · ボット挙動なし |
| <img src="assets/icons/benchmarks/browserscan.svg" width="20" height="20" align="absmiddle" /> **[BrowserScan](https://www.browserscan.net)** | WebGL レポート・Canvas・`Intl` API・言語ヘッダー・タイムゾーン・Bot 信号の深層クロス検証 | ![100%](https://img.shields.io/badge/Authenticity-100%25-10b981) · Bot Detection: No |
| <img src="assets/icons/benchmarks/browsercheak.svg" width="20" height="20" align="absmiddle" /> **[BrowserCheak](https://browsercheak.com)** | 100 点満点の指紋整合性スコア・WebRTC リーク検査・プロキシ / VPN・自動化チェック | ![100/100](https://img.shields.io/badge/Score-100%20%2F%20100-10b981) · 矛盾なし · WebRTC リークなし |
| <img src="assets/icons/benchmarks/browserinsight.svg" width="20" height="20" align="absmiddle" /> **[BrowserInsight](https://browserinsight.com)** | Canvas・WebGL・フォントの改ざん検知・プロキシ安全性・ボットリスク評価 | ![PASS](https://img.shields.io/badge/Fingerprint-No%20Masking%20Detected-10b981) · Bot: Normal · Proxy: Safe |
| <img src="assets/icons/benchmarks/cloudflare.svg" width="20" height="20" align="absmiddle" /> **[Cloudflare Turnstile](https://ippure.com)** | Cloudflare 人間認証チャレンジ検証（Non-Interactive モード & Managed モード） | ![PASS](https://img.shields.io/badge/Turnstile-Silent%20PASS-10b981) · Non-Interactive `1216 ms` · Managed `755 ms`（クリック不要） |
| <img src="assets/icons/benchmarks/ippure.svg" width="20" height="20" align="absmiddle" /> **[IPPure · FingerprintJS v3+](https://ippure.com)** | 商用 FingerprintJS v3+ によるプロファイル間の識別子独立性および決定論的シード安定性 | ![ISOLATED](https://img.shields.io/badge/FingerprintJS%20v3%2B-Independent%20Hash-6960fc) · 環境ごとに独立かつ安定 |

---

## プラットフォーム別テスト通過率＆実機検証

| OS | 自動テスト通過率 (CI) | パッケージ | 実機シミュレーション検証 |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **18 / 18 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | ネイティブ C++ カーネル · ゼロ拡張 · ゼロ JS フック · `Intl`/WebGL/Canvas/Audio 完全整合 |
| **Windows** (`x64`) | **18 / 18 (100%)** | `.zip` (`KuroMask.exe`) | `windows-latest` MSVC ビルド＆テスト合格 |
| **Linux** (`x64`) | **18 / 18 (100%)** | `.tar.gz` (`kuromask`) | `ubuntu-latest` WebKitGTK ビルド＆テスト合格 |
| **Android** (`arm64-v8a` / `x64`) | **自動 APK ビルド** | `.apk` (`KuroMask-<ver>-android-universal.apk`) | Rust JNI 制御面 + 分離 WebView + `VpnService` + モバイル最適化 UI |

> **エンジンモード**: 推奨の **C++ 指紋カーネル（`fingerprint-chromium`）** では、各プロファイル固有の `fingerprint_seed`・対象 OS/バージョン・CPU/メモリ・タイムゾーン・言語を C++ ネイティブ起動オプション（`--fingerprint` / `--fingerprint-platform` / `--fingerprint-brand=Chrome` 等）へ直接マッピング。拡張機能や JS ラッパーを一切注入しないため、プロトタイプ検出・スタックトレース検出・バージョン不整合（Version Lie）を根本的に排除します。

---

## AI エージェント連携ガイド

KuroMask は GUI モードおよび `--headless` デーモンモードの双方でローカル専用の **L1 REST API**（`http://127.0.0.1:17980`）を提供しており、**Claude Code / Codex / Cursor / Antigravity / OpenClaw / MCP サーバー**などの AI エージェントから独立プロファイルの作成、C++ 指紋カーネルの自動ローテーション、プロキシ検証、オンデマンド CDP 接続（`Patchright` / `nodriver` / `Zendriver`）を直接制御できます：

- **[AGENTS.md](AGENTS.md)** — 自律型 AI エージェント向けの簡潔な運用ガイド（起動検知・5 ステップ手順・API 早見表・厳守すべきガードレール）。
- **[docs/AI_AGENT_GUIDE.md](docs/AI_AGENT_GUIDE.md)** — 全 REST API リファレンス、`curl` および Python（`Patchright` / `nodriver`）による CDP 接続コード例、MCP ツール設計パターン、エラー対処表。

```bash
# 1. ヘッドレス制御面を起動（起動中のデスクトップアプリもそのまま利用可能）
./kuromask --headless --listen 127.0.0.1:17980

# 2. 自動化有効＋C++ 指紋カーネル自動ローテーションでプロファイル作成
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles -H 'Content-Type: application/json' \
  -d '{"name":"agent-01","kernel_version":"auto","automation_enabled":true,"automation_engine":"patchright"}'

# 3. 起動（出口 IP 事前チェックを自動実行）し、ローカル cdp_endpoint を取得
curl -s -X POST http://127.0.0.1:17980/api/v1/profiles/<profile_id>/start -H 'Content-Type: application/json' -d '{}'
```

---

## ダウンロード

ビルド済みパッケージは **[Releases](https://github.com/tim-today/KuroMask/releases)** から入手できます：

| OS | アーキテクチャ | パッケージ |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |
| **Android** | `arm64-v8a` / `x86_64` | `KuroMask-<ver>-android-universal.apk` |

> **動作要件**: デフォルト推奨の **C++ 指紋カーネル（`fingerprint-chromium`）**（設定画面から進捗バー付きでワンクリック導入可能）。  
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

[PolyForm Noncommercial License 1.0.0](LICENSE)（商用利用禁止）— 個人学習・研究・テストおよび非営利目的での利用に限り無償で利用できます。**あらゆる商用利用（再販、パッケージ販売、有償 SaaS / ホスティング、営利事業での利用など）は禁止**されています。商用ライセンスについては作者までお問い合わせください。

### ネイティブブラウザモード

新規環境はデフォルトで **C++ 指紋カーネル** によるマルチ指紋分離を使用します。一般タブで **公式 Google Chrome** を選択することも可能です（**指紋差なし・Cookie / ストレージ / IP のみ隔離**、プロキシ・WebRTC 設定を維持しアプリの拡張機能は読み込みません）。作成後のモード変更はできません。指定ブラウザが見つからない場合は起動を中止します。
