<div align="center">

# うさぎアバターメーカー / Usagi Avatar Maker

**実在のうさぎ13種から、ブラウザーだけで「うちの子」3Dアバターを作って VRM 1.0・Unity・U.N. Avatar へ書き出せる Web アプリ**<br>
*Serverless Rust/WASM + WebGPU browser app to craft custom 3D rabbit avatars from 13 real species presets and export to VRM 1.0, Unity & U.N. Avatar.*

[![Try Web App](https://img.shields.io/badge/Web_App-Open_Now-c9a86a?style=flat-square&labelColor=232146)](https://usagi-avatar-maker.usagi.network/)
[![Release](https://img.shields.io/github/v/release/usagi/usagi-avatar-maker?style=flat-square&color=5c568c&labelColor=232146)](https://github.com/usagi/usagi-avatar-maker/releases/latest)
[![License: MIT](https://img.shields.io/badge/Code_License-MIT-5c568c?style=flat-square&labelColor=232146)](LICENSE)
[![Tech](https://img.shields.io/badge/Rust%2FWASM-WebGPU-5c568c?style=flat-square&labelColor=232146)](https://usagi-avatar-maker.usagi.network/)

[**▶ アプリを開く / Open the Maker**](https://usagi-avatar-maker.usagi.network/) ｜ [取扱説明書 (JA)](docs/manual.ja.md) ｜ [User Manual (EN)](docs/manual.en.md) ｜ [日本語](#日本語) ｜ [English](#english)

<a href="https://usagi-avatar-maker.usagi.network/">
  <img src="docs/media/og-ja.webp" alt="うさぎアバターメーカー / Usagi Avatar Maker" width="840">
</a>

</div>

---

## 日本語

実在のうさぎ（ウサギ・ノウサギ・ナキウサギ）13種類の見本から、耳・顔つき・体格・毛色や模様を自由に組み合わせて好みの一羽を作れる Web アプリです。Rust / WebAssembly と WebGPU により、アカウント登録もアプリケーションサーバーも不要で、すべてブラウザー上で完結します。

初回はブラウザーの言語に合わせて日本語または英語で開きます（画面上部からいつでも切替可能）。

- **アプリを開く（WebGPU 対応ブラウザー）**: https://usagi-avatar-maker.usagi.network/
- **取扱説明書（3 ステップ・FAQ）**: [docs/manual.ja.md](docs/manual.ja.md)
- **公式紹介・遊び方**: https://usagi.network/software/usagi-avatar-maker/
- **アバター利用条件**: https://usagi.network/software/usagi-avatar-maker/terms/
- **法人・団体向けプレミアムライセンス**: [案内](https://usagi.network/software/usagi-avatar-maker/#premium) ｜ [BOOTH](https://usagi-network.booth.pm/items/9466284)

### 15秒プレビュー

https://github.com/user-attachments/assets/9627af58-59a0-494b-a570-c8b7ca8172e1

### できること

| 小さな図鑑（実在13種をブレンド） | 毛色・模様（夏毛・冬毛も調整） |
|---|---|
| ![13種類の見本から選べる小さな図鑑](docs/media/ja-02-guide.webp) | ![毛色と模様のカスタマイズ画面](docs/media/ja-05-coat.webp) |
| **撮影スタジオ（8種のしぐさ・透過PNG・動画）** | **書き出し・共有（Unity / VRM 1.0 / U.N. Avatar）** |
| ![しぐさを止めて撮影できるフォトスタジオ](docs/media/ja-03-studio.webp) | ![Unity・VRM 1.0・U.N. Avatarの書き出し画面](docs/media/ja-04-export.webp) |

- **うちの子に似せる**: 飼いうさぎの毛色を17色から選び、ブロークン（白地に斑）にもできます。斑はうさぎの体をタップして置き、輪を引いて動かしたり大きさを変えたりできます。
- **一羽を作って、また会う**: 13種類の見本からパーツや体格を組み合わせ、候補を見比べてさらに混ぜることができます。以前の版で作った子は前の体のまま開きます。8種類のしぐさ（うたっち、耳洗い 等）を好きな瞬間で止めて透過 PNG で撮影し、しぐさ全体を MP4 の動画でも残せます。
- **ローカル保存と共有**: アルバムと候補はこのブラウザーに保存されます。サイトデータを消す前や別端末へ移る際は、**アルバムの ZIP バックアップ／復元**（アルバム用写真 380×236 WebP・各撮影時の設計図/作者/連絡先・履歴をまとめて移行／撮影スタジオの高解像度 PNG は別保管／1 ZIP あたり上限 500 枚）または一羽ごとの設計図を使ってください。共有リンクには一羽の名前や造形が含まれます。

### Unity / VRM 1.0 / U.N. Avatar で使う

#### Unity（四足版・人型版・VRChat）
先に Unity プロジェクトへ **lilToon**（VRChat 用に自動セットアップする場合は **VRChat Avatars SDK 3.x** も）を導入してください。メーカーの「この子を渡す」で四足版または人型版を選び、「次へ」で被毛を選択します。

- **lilToon のみ**（標準）
- **lilToon ＋ UAM Fleece**（長毛の四足版・人型版に毛束を追加／人型版は VRChat PC `Good` 枠内・Built-in Render Pipeline 専用。短毛は `lilToon` のみ）

保存した `.unitypackage` の中身をすべてインポートすると `RabbitRig/Rabbit.prefab`（人型選択時は `HumanoidRig/Rabbit.prefab`、VRChat SDK 3.x 検出時は **`HumanoidRig/VRChat.prefab`** も）が自動生成されます。

#### U.N. Avatar（配信・通話）
「U.N. Avatar で使う」で保存した `.unavatar` を、U.N. Avatar 2.4 以降の窓へドラッグします。Unity も lilToon も要りません。毛並み・耳と尾の揺れ・まばたきと口の動きが入っています。

<details>
<summary>検証環境とセットアップ詳細（Unity / VRM 1.0）</summary>

- **Unity 検証環境**: Unity 2022.3.22f1 / Built-in Render Pipeline / lilToon 2.3.4 / VRChat Avatars SDK 3.10.6
- **しぐさ8種**: 同梱の `RabbitRig/Rabbit.prefab` 用です。
- **人型版（`HumanoidRig/Rabbit.prefab` / `VRChat.prefab`）**: `VRChat.prefab` には `VRCAvatarDescriptor`・耳と尾の `VRCPhysBone`・`Sit` / `Sniff` / `Close Eyes` メニュー（FX 2 レイヤー・テクスチャ圧縮＋ストリーミング設定済み）が含まれます。付属の座り・立ちクリップを別コントローラーで使う場合も、各ステートの **Foot IK はオフ** にしてください。
- **VRM 1.0**: 立ち姿で書き出し、可逆 PNG 圧縮・サムネイル埋込・耳と尾の `VRMC_springBone`・表情プリセット（`blink` / `blinkLeft` / `blinkRight`、`aa`/`ih`/`ou`/`ee`/`oh`、`neutral`/`happy`/`relaxed`/`surprised`、カスタム `lip`/`nostril`）に対応しています。使用するアプリで白い毛の陰影が飛ぶ場合は「**白飛びを抑える**」をオンにしてください（設計図やアプリ内の毛色は変わりません）。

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

- **アプリ本体・同梱 Unity エディター用スクリプト・UAM Fleece シェーダー**: [MIT ライセンス](LICENSE)（再配布時は各ファイル内の著作権表示と許諾文を残してください）。UAM Fleece に同梱する `UAMLightVolumes.cginc` は [VRC Light Volumes](https://github.com/REDSIM/VRCLightVolumes)（RED_SIM、MIT）の写しです。
- **公式メーカーで作成したうさぎアバター**: [うさぎアバター利用条件](https://usagi.network/software/usagi-avatar-maker/terms/)（リポジトリ内 [app/avatar-terms.js](app/avatar-terms.js)、Unity パッケージ内 `UsagiAvatar.txt`）が適用されます。
  - **個人・個人事業**: 収益化を含め **無料**（クレジット・連絡不要）。
  - **法人・団体の活動での利用**: 無料特例を除き **プレミアムライセンス** が必要です（[案内](https://usagi.network/software/usagi-avatar-maker/#premium) / [BOOTH](https://usagi-network.booth.pm/items/9466284)）。
- **サードパーティ著作権表示**: [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md)。依存更新時は [unpm-gate](https://crates.io/crates/unpm-build) で再生成します。

```sh
cargo install unpm-build --version 2.0.0 --no-default-features --features gate --bin unpm-gate --locked
unpm-gate run --config app/unpm-gate.json --write
```

---

## English

Create a custom 3D rabbit avatar directly in your browser using thirteen real lagomorph species and breeds (rabbits, hares, and pika) as starting points. Powered by Rust, WebAssembly, and WebGPU — no account, login, or application server is required.

The studio opens in Japanese for Japanese browsers and English otherwise. Use the language menu at the top to switch anytime without losing your place (shared links do not change the recipient's language).

- **Open the Maker (WebGPU browser)**: https://usagi-avatar-maker.usagi.network/
- **User Manual (3-step guide & FAQ)**: [docs/manual.en.md](docs/manual.en.md)
- **Official Guide**: https://usagi.network/software/usagi-avatar-maker/en/
- **Avatar Terms of Use (EN reference)**: https://usagi.network/software/usagi-avatar-maker/en/terms/
- **Premium License (for organizations)**: [Overview](https://usagi.network/software/usagi-avatar-maker/en/#premium) · [BOOTH (Japanese listing)](https://usagi-network.booth.pm/items/9466284)

<div align="center">
  <a href="https://usagi-avatar-maker.usagi.network/">
    <img src="docs/media/og-en.webp" alt="Usagi Avatar Maker" width="760">
  </a>
</div>

### Highlights

| Field Guide (13 real species & breeds) | Coat & Markings |
|---|---|
| ![Field Guide with 13 real species presets](docs/media/en-02-guide.webp) | ![Coat colors and markings editor](docs/media/en-05-coat.webp) |
| **Photo Studio (8 motions, transparent PNG, video)** | **Share & Export (Unity / VRM 1.0 / U.N. Avatar)** |
| ![Photo studio capturing ear wash motion](docs/media/en-03-studio.webp) | ![Unity, VRM 1.0 and U.N. Avatar export page](docs/media/en-04-export.webp) |

- **Match your own rabbit**: Choose from 17 real coat colors, solid or broken (patches on white). Tap the rabbit to add a spot, then drag its ring to move or resize it.
- **Create and revisit**: Start from the field guide, mix ears, faces, body proportions, coats, and markings, save looks to compare and blend, and pause any of 8 motions to capture transparent PNG portraits, or save the whole motion as an MP4 video. Rabbits made in an earlier version open with the body they had.
- **Local-first storage**: Albums and saved looks live locally in your browser. Use **album ZIP backup & restore** to move your album portraits (380×236 WebP), saved design/creator/contact per photo, and history across browsers/devices (high-res Photo Studio PNGs are saved separately; 500 photos per ZIP limit), or export a single-rabbit design file via Share. Shared links include the design, name, and any creator/contact info you enter.

### Unity, VRM 1.0 & U.N. Avatar Export

Install **lilToon** in your Unity project first (plus **VRChat Avatars SDK 3.x** if you want automatic VRChat setup). Under **Share**, pick quadruped or humanoid, then choose fur rendering:

- **lilToon only** (default)
- **lilToon + UAM Fleece** (adds fur tufts to long-haired quadrupeds and Humanoid avatars within VRChat's PC `Good` limit, Built-in Render Pipeline only — no separate Fleece installation needed)

For streams and calls, choose **Use in U.N. Avatar** and drag the saved `.unavatar` into U.N. Avatar 2.4 or later. It carries the fur, swaying ears and tail, blinking, and mouth movement; neither Unity nor lilToon is needed.

<details>
<summary>Tested Unity environment & VRM 1.0 notes</summary>

- **Tested environment**: Unity 2022.3.22f1, Built-in Render Pipeline, lilToon 2.3.4, VRChat Avatars SDK 3.10.6.
- **Quadruped (`RabbitRig/Rabbit.prefab`)**: Supports all 8 included motions.
- **Humanoid (`HumanoidRig/Rabbit.prefab` / `VRChat.prefab`)**: Toggle `Sit` in Animator Parameters during playback. When VRChat Avatars SDK 3.x is detected, `HumanoidRig/VRChat.prefab` is auto-built with `VRCAvatarDescriptor`, ear/tail `VRCPhysBone`, `Sit` / `Sniff` / `Close Eyes` menu toggles (2-layer FX), and compressed streaming textures. Keep **Foot IK off** when reusing the included sit/stand clips in another controller.
- **VRM 1.0**: Exports an upright rabbit with lossless PNG compression, an embedded thumbnail, `VRMC_springBone` for ears and tail, and expressions (`blink` / `blinkLeft` / `blinkRight`, lip-sync `aa`/`ih`/`ou`/`ee`/`oh`, `neutral`/`happy`/`relaxed`/`surprised`, plus custom `lip`/`nostril`). Original colors are the default; enable **Protect highlights** if white fur loses detail in your viewer (affects exported textures only).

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

- **Application code, bundled Unity editor scripts, and UAM Fleece shader**: [MIT License](LICENSE). Retain copyright and permission notices when redistributing. The `UAMLightVolumes.cginc` bundled with UAM Fleece is a copy of [VRC Light Volumes](https://github.com/REDSIM/VRCLightVolumes) (RED_SIM, MIT).
- **Rabbits created with the official maker**: Covered by the [Rabbit Avatar Terms of Use](https://usagi.network/software/usagi-avatar-maker/en/terms/) (also in [app/avatar-terms.js](app/avatar-terms.js) and `UsagiAvatar.txt` inside Unity packages).
  - **Individuals & sole proprietors**: Free, including commercial use (no credit or notice required).
  - **Organizations**: Some qualify for free use; others require a [Premium License](https://usagi.network/software/usagi-avatar-maker/en/#premium) (note: the [BOOTH listing](https://usagi-network.booth.pm/items/9466284) is in Japanese).
  - The English translation is provided for reference; **the Japanese original prevails**.
- **Third-party notices**: [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md).
