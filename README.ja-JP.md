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
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-38bdf8" alt="Platforms" />
  <img src="https://img.shields.io/badge/i18n-EN%20%7C%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87%20%7C%20%E6%97%A5%E6%9C%AC%E8%AA%9E-10b981" alt="i18n" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-918fa1" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/images/gui-preview.png" alt="KuroMask Studio Preview" width="100%" />
</p>

---

## 主な機能

- **完全分離されたマルチプロファイル＆タブ自動復元**: 各プロファイルに独立した `--user-data-dir`、決定論的指紋シード、Cookie を割り当て。終了時に開いていたタブを記憶し、次回起動時に自動で復元します。
- **ネイティブ C++ 指紋カーネル（`fingerprint-chromium`）＆ワンクリック導入**: macOS (`arm64`/`x64`)・Windows (`x64`)・Linux (`x64`) 向けに C++ パッチ済み **fingerprint-chromium** を設定画面からワンクリック導入可能。各プロファイルの `--fingerprint` シード・OS/バージョン・CPU/メモリ・Canvas/WebGL/Audio/フォントノイズ・タイムゾーン・言語を C++/Blink 層でネイティブ適用し、**`--load-extension` ゼロ・JS プロトタイプ改変ゼロ・自動化フラグゼロ** で高いステルス性と Google ログイン互換性を両立します。公式 Google Chrome や Chrome for Testing 134 への切替にも対応。
- **ゼロ MITM プロキシブリッジ＆疎通テスト**: 認証付き **HTTPS (TLS) / HTTP / SOCKS5** と **SSH トンネル**をリモート DNS 付きで透過中継し、フォーム内の **テスト** ボタンで即時検証可能。TLS 復号を行わずネイティブ TLS / HTTP/2 指紋を維持します。
- **純 Rust SSH トンネル＆ワンクリック遠隔プロキシウィザード**: 外部 `ssh` 不要の純 Rust SSH2 トンネルに加え、**3 ステップ SSH プロキシウィザード**を内蔵。サーバー上の既存プロキシ自動検出・ワンクリック再利用（重複構築防止）、空き TCP ポート自動検出、**HTTPS (`http+tls`) / SOCKS5** プロキシの自動構築（GOST v3 + SOCKS5 のみ Python で代替可能 + `systemd`）とワンクリック削除に対応します。
- **出口 IP・タイムゾーン・言語の自動整合**: 出口 IP 事前チェックでタイムゾーン・位置情報・WebRTC IP を自動整合し、`ja-JP` / `en-US` / `zh-CN` 等のブラウザ表示言語も確実に反映します。
- **一括操作＆別マシンへの完全移行**: 複数選択による**プロキシ一括設定**および**一括バンドル ZIP 出力・復元**（設定・Cookie・ログイン状態・保存タブごと移行可能）に対応。内蔵翻訳拡張やオンデマンド自動化（`Patchright` / `nodriver` / `Zendriver`、デフォルト無効）も備えています。
- **省スペース折りたたみ式・多言語デスクトップアプリ**: 左アイコンレールと右オンデマンド検査パネルを折りたたみ可能。**English**・**简体中文**・**日本語** をリアルタイム切替できます。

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

## プラットフォーム別テスト通過率＆実機検証

| OS | 自動テスト通過率 (CI) | パッケージ | 実機シミュレーション検証 |
| :--- | :---: | :---: | :--- |
| **macOS** (`arm64` / `x64`) | **9 / 9 (100%)** | `.dmg` + `.zip` (`KuroMask.app`) | HTTP `Sec-CH-UA*` (12 項目) · `NavigatorUAData` · WebGL/Canvas/Audio · 同期 `iframe` · `Worker` · グローバル漏洩ゼロ |
| **Windows** (`x64`) | **9 / 9 (100%)** | `.zip` (`KuroMask.exe`) | `windows-latest` MSVC ビルド＆テスト合格 |
| **Linux** (`x64`) | **9 / 9 (100%)** | `.tar.gz` (`kuromask`) | `ubuntu-latest` WebKitGTK ビルド＆テスト合格 |

> **エンジンモード**: 推奨の **C++ 指紋カーネル（`fingerprint-chromium`）** では、各プロファイル固有の `fingerprint_seed`・対象 OS/バージョン・CPU/メモリ・タイムゾーン・言語を C++ ネイティブ起動オプション（`--fingerprint` / `--fingerprint-platform` / `--fingerprint-brand=Chrome` 等）へ直接マッピング。拡張機能や JS ラッパーを一切注入しないため、プロトタイプ検出・スタックトレース検出・バージョン不整合（Version Lie）を根本的に排除します。

---

## ダウンロード

ビルド済みパッケージは **[Releases](https://github.com/tim-today/KuroMask/releases)** から入手できます：

| OS | アーキテクチャ | パッケージ |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (`arm64`) | `KuroMask-<ver>-macos-arm64.dmg` / `.zip` |
| **macOS** | Intel (`x86_64`) | `KuroMask-<ver>-macos-x64.dmg` / `.zip` |
| **Windows** | `x86_64` | `KuroMask-<ver>-windows-x64.zip` |
| **Linux** | `x86_64` | `KuroMask-<ver>-linux-x64.tar.gz` |

> **動作要件**: Chromium / Chrome for Testing（設定画面からワンクリック導入可能、完全指紋エンジン対応）。  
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

### ネイティブブラウザモード

新規作成時に一般タブでシステム Chrome または Chrome for Testing を選択できます。専用のデータディレクトリを使用し、プロキシ、WebRTC、任意のデバッグ設定を維持します。UA、言語、タイムゾーン、表示にはブラウザの標準設定を使用し、アプリの拡張機能は読み込みません。作成後のモード変更はできません。既存の環境は全体設定を継承します。Chrome for Testing は個別に更新してください。指定ブラウザが見つからない場合は起動を中止します。
