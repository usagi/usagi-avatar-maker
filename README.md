<div align="center">

# うさぎアバターメーカー / Usagi Avatar Maker

**実在のうさぎ9種から、ブラウザーだけで「うちの子」3Dアバターを作って VRM 1.0・Unity へ書き出せる Web アプリ**<br>
*Serverless Rust/WASM + WebGPU browser app to craft custom 3D rabbit avatars from 9 real species presets and export to VRM 1.0 & Unity.*

[![Try Web App](https://img.shields.io/badge/Web_App-Open_Now-c9a86a?style=flat-square&labelColor=232146)](https://usagi-avatar-maker.usagi.network/)
[![Release](https://img.shields.io/github/v/release/usagi/usagi-avatar-maker?style=flat-square&color=5c568c&labelColor=232146)](https://github.com/usagi/usagi-avatar-maker/releases/latest)
[![License: MIT](https://img.shields.io/badge/Code_License-MIT-5c568c?style=flat-square&labelColor=232146)](LICENSE)
[![Tech](https://img.shields.io/badge/Rust%2FWASM-WebGPU-5c568c?style=flat-square&labelColor=232146)](https://usagi-avatar-maker.usagi.network/)

[**▶ アプリを開く / Open the Maker**](https://usagi-avatar-maker.usagi.network/) ｜ [日本語](#日本語) ｜ [English](#english)

<a href="https://usagi-avatar-maker.usagi.network/">
  <img src="docs/media/og-ja.webp" alt="うさぎアバターメーカー / Usagi Avatar Maker" width="840">
</a>

</div>

---

## 日本語

実在のうさぎ（ウサギ・ノウサギ・ナキウサギ）9種類の見本から、耳・顔つき・体格・毛色や模様を自由に組み合わせて好みの一羽を作れる Web アプリです。Rust / WebAssembly と WebGPU により、アカウント登録もアプリケーションサーバーも不要で、すべてブラウザー上で完結します。

初回はブラウザーの言語に合わせて日本語または英語で開きます（画面上部からいつでも切替可能）。

- **アプリを開く（WebGPU 対応ブラウザー）**: https://usagi-avatar-maker.usagi.network/
- **公式紹介・遊び方**: https://usagi.network/software/usagi-avatar-maker/
- **アバター利用条件**: https://usagi.network/software/usagi-avatar-maker/terms/
- **法人・団体向けプレミアムライセンス**: [案内](https://usagi.network/software/usagi-avatar-maker/#premium) ｜ [BOOTH](https://usagi-network.booth.pm/items/9466284)

### 15秒プレビュー

https://github.com/user-attachments/assets/9627af58-59a0-494b-a570-c8b7ca8172e1

### できること

| 小さな図鑑（実在9種をブレンド） | 毛色・模様（夏毛・冬毛も調整） |
|---|---|
| ![9種類の見本から選べる小さな図鑑](docs/media/ja-02-guide.webp) | ![毛色と模様のカスタマイズ画面](docs/media/ja-05-coat.webp) |
| **撮影スタジオ（8種のしぐさ・透過PNG）** | **書き出し・共有（Unity / VRM 1.0 / 設計図）** |
| ![しぐさを止めて撮影できるフォトスタジオ](docs/media/ja-03-studio.webp) | ![UnityとVRM 1.0の書き出し画面](docs/media/ja-04-export.webp) |

- **一羽を作って、また会う**: 9種類の見本からパーツや体格を組み合わせ、候補を見比べてさらに混ぜることができます。8種類のしぐさ（うたっち、耳洗い 等）を好きな瞬間で止めて透過 PNG で撮影できます。
- **ローカル保存と共有**: アルバムと候補はこのブラウザーに保存されます。サイトデータを消す前や別端末へ移る際は、残したい一羽ごとに設計図を保存してください（写真は別途 PNG で保存）。共有リンクには一羽の名前や造形が含まれます。

### Unity / VRM 1.0 で使う

#### Unity（四足版・人型版）
先に Unity プロジェクトへ **lilToon** を導入してください。メーカーの「保存・共有」で四足版または人型版を選び、「次へ」で被毛を選択します。

- **lilToon のみ**（標準）
- **lilToon ＋ UAM Fleece**（長毛の四足版に毛束を追加／Built-in Render Pipeline 専用。人型を選んだ場合は同梱の四足版に適用）

保存した `.unitypackage` の中身をすべてインポートすると `RabbitRig/Rabbit.prefab` が生成されます（UAM Fleece の追加インストールは不要）。

<details>
<summary>検証環境とセットアップ詳細（Unity / VRM 1.0）</summary>

- **Unity 検証環境**: Unity 2022.3.22f1 / Built-in Render Pipeline / lilToon 2.3.4
- **しぐさ8種**: 同梱の `RabbitRig/Rabbit.prefab` 用です。
- **人型版（`HumanoidRig/Rabbit.prefab`）**: 再生中に Animator の Parameters で `Sit` をオンにすると座り、オフにすると立ちます。付属の座り・立ちクリップを別コントローラーで使う場合も、各ステートの **Foot IK はオフ** にしてください。
- **VRM 1.0**: 立ち姿で書き出し、毛並みを色と形で表現します。初期設定は元の毛色で書き出します。使用するアプリで白い毛の陰影が飛ぶ場合は「**白飛びを抑える**」をオンにしてください（設計図やアプリ内の毛色は変わりません）。

</details>

### ローカルで動かす

Rust、`wasm32-unknown-unknown` ターゲット、`wasm-pack 0.15.0`、Node.js 24 を使用します。空の出力先が必要なため、既存の `dist` がある場合は先に別名で保管してください。

```sh
rustup target add wasm32-unknown-unknown
node app/build-site.mjs
python -m http.server 18760 --bind 127.0.0.1 --directory dist
```

WebGPU 対応ブラウザーで `http://127.0.0.1:18760/` を開きます。静的サイトには `dist` の中身だけを配置します。

### ソースの歩き方

| 読みたいこと | ファイル |
|---|---|
| 図鑑と編集画面 | [field-guide.js](app/field-guide.js)、[atelier.js](app/atelier.js) |
| 造形と描画（Rust / WebGPU） | [model.rs](app/src/model.rs)、[lib.rs](app/src/lib.rs) |
| 保存と共有 | [album.js](app/album.js)、[avatar-data.js](app/avatar-data.js) |
| 初回表示と配布ビルド | [bake-first.mjs](app/bake-first.mjs)、[build-site.mjs](app/build-site.mjs) |

形と毛は書籍・論文・標本・生体写真の観察をもとに作っています。出典は [research/SOURCES.md](research/SOURCES.md) にまとめています（資料そのものは再配布しません）。

### ライセンス・利用条件

- **アプリ本体・同梱 Unity エディター用スクリプト・UAM Fleece シェーダー**: [MIT ライセンス](LICENSE)（再配布時は各ファイル内の著作権表示と許諾文を残してください）。
- **公式メーカーで作成したうさぎアバター**: [うさぎアバター利用条件](https://usagi.network/software/usagi-avatar-maker/terms/)（リポジトリ内 [app/avatar-terms.js](app/avatar-terms.js)、Unity パッケージ内 `UsagiAvatar.txt`）が適用されます。
  - **個人・個人事業**: 収益化を含め **無料**（クレジット・連絡不要）。
  - **法人・団体の活動での利用**: 無料特例を除き **プレミアムライセンス** が必要です（[案内](https://usagi.network/software/usagi-avatar-maker/#premium) / [BOOTH](https://usagi-network.booth.pm/items/9466284)）。
- **サードパーティ著作権表示**: [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md)。依存更新時は [unpm-gate](https://crates.io/crates/unpm-build) で再生成します。

```sh
cargo install unpm-build --version 1.2.0 --no-default-features --features gate --bin unpm-gate --locked
unpm-gate run --config app/unpm-gate.json --write
```

---

## English

Create a custom 3D rabbit avatar directly in your browser using nine real lagomorph species and breeds (rabbits, hares, and pika) as starting points. Powered by Rust, WebAssembly, and WebGPU — no account, login, or application server is required.

The studio opens in Japanese for Japanese browsers and English otherwise. Use the language menu at the top to switch anytime without losing your place (shared links do not change the recipient's language).

- **Open the Maker (WebGPU browser)**: https://usagi-avatar-maker.usagi.network/
- **Official Guide**: https://usagi.network/software/usagi-avatar-maker/en/
- **Avatar Terms of Use (EN reference)**: https://usagi.network/software/usagi-avatar-maker/en/terms/
- **Premium License (for organizations)**: [Overview](https://usagi.network/software/usagi-avatar-maker/en/#premium) · [BOOTH (Japanese listing)](https://usagi-network.booth.pm/items/9466284)

<div align="center">
  <a href="https://usagi-avatar-maker.usagi.network/">
    <img src="docs/media/og-en.webp" alt="Usagi Avatar Maker" width="760">
  </a>
</div>

### Highlights

| Field Guide (9 real species & breeds) | Coat & Markings |
|---|---|
| ![Field Guide with 9 real species presets](docs/media/en-02-guide.webp) | ![Coat colors and markings editor](docs/media/en-05-coat.webp) |
| **Photo Studio (8 motions, transparent PNG)** | **Share & Export (Unity / VRM 1.0)** |
| ![Photo studio capturing ear wash motion](docs/media/en-03-studio.webp) | ![Unity and VRM 1.0 export modal](docs/media/en-04-export.webp) |

- **Create and revisit**: Start from the field guide, mix ears, faces, body proportions, coats, and markings, save looks to compare and blend, and pause any of 8 motions to capture transparent PNG portraits.
- **Local-first storage**: Albums and saved looks live locally in your browser. Export a design file via Share before clearing site data or switching devices (save photos separately as PNGs). Shared links include the design, name, and any creator/contact info you enter.

### Unity & VRM 1.0 Export

Install **lilToon** in your Unity project first. Under **Share**, pick quadruped or humanoid, then choose fur rendering:

- **lilToon only** (default)
- **lilToon + UAM Fleece** (adds fur tufts to long-haired quadrupeds in Built-in Render Pipeline; in the humanoid package it applies to the included quadruped only — no separate Fleece installation needed)

<details>
<summary>Tested Unity environment & VRM 1.0 notes</summary>

- **Tested environment**: Unity 2022.3.22f1, Built-in Render Pipeline, lilToon 2.3.4.
- **Quadruped (`RabbitRig/Rabbit.prefab`)**: Supports all 8 included motions.
- **Humanoid (`HumanoidRig/Rabbit.prefab`)**: Toggle `Sit` in Animator Parameters during playback. Keep **Foot IK off** when reusing the included sit/stand clips in another controller.
- **VRM 1.0**: Exports an upright rabbit with fur represented by shape and color. Original colors are the default; enable **Protect highlights** if white fur loses detail in your viewer (affects exported textures only).

</details>

### Run Locally

Requires Rust, `wasm-pack 0.15.0`, and Node.js 24. Keep any previous `dist` directory under a different name before building.

```sh
rustup target add wasm32-unknown-unknown
node app/build-site.mjs
python -m http.server 18760 --bind 127.0.0.1 --directory dist
```

Open `http://127.0.0.1:18760/` in a WebGPU browser. Deploy only the contents of `dist` to a static host.

### Source & References

Start with [field-guide.js](app/field-guide.js), [atelier.js](app/atelier.js), [model.rs](app/src/model.rs), [lib.rs](app/src/lib.rs), [album.js](app/album.js), [avatar-data.js](app/avatar-data.js), [language.js](app/language.js), and [build-site.mjs](app/build-site.mjs). Species morphology and coat references are documented in [research/SOURCES.md](research/SOURCES.md) (the reference materials themselves are not redistributed).

### License & Terms

- **Application code, bundled Unity editor scripts, and UAM Fleece shader**: [MIT License](LICENSE). Retain copyright and permission notices when redistributing.
- **Rabbits created with the official maker**: Covered by the [Rabbit Avatar Terms of Use](https://usagi.network/software/usagi-avatar-maker/en/terms/) (also in [app/avatar-terms.js](app/avatar-terms.js) and `UsagiAvatar.txt` inside Unity packages).
  - **Individuals & sole proprietors**: Free, including commercial use (no credit or notice required).
  - **Organizations**: Some qualify for free use; others require a [Premium License](https://usagi.network/software/usagi-avatar-maker/en/#premium) (note: the [BOOTH listing](https://usagi-network.booth.pm/items/9466284) is in Japanese).
  - The English translation is provided for reference; **the Japanese original prevails**.
- **Third-party notices**: [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md).
