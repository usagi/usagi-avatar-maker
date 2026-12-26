# うさぎアバターメーカー 取扱説明書

[English Manual](manual.en.md) ｜ [アプリを開く](https://usagi-avatar-maker.usagi.network/) ｜ [README](../README.md)

---

## 3 ステップではじめる

1. **図鑑から選んで混ぜる** — 「小さな図鑑」で実在のうさぎ 13 種からベースを選び、耳・顔・体格を自由に調整します（複数種のブレンドや候補比較も可）。以前の版で作った子は前の体のまま開き、「見本」の「新しい体で会う」で今の体に変えられます。
2. **毛色・模様と撮影** — 飼いうさぎは、オレンジやチンチラなど 17 種の毛色とブロークン（白地に斑）を一度の操作で選べます。「背と脇」を開いてうさぎの体をタップすると斑を置け、輪を引いて動かしたり大きさを変えたりできます。夏毛・冬毛や模様を整え、撮影スタジオで 8 種類のしぐさを好きな瞬間に止めて透過 PNG で撮影できます。しぐさ全体を MP4 の動画でも保存できます。
3. **保存・書き出し** — 上部の「保存・共有」（または編集シート末尾の「この子を渡す」）から、**VRM 1.0**・**Unity（VRChat）**・**U.N. Avatar**・**一羽の設計図**・**共有リンク**を選びます。

---

## 画面の見かた

| 小さな図鑑（13 種の見本・ブレンド） | 毛色・模様（夏毛・冬毛・模様） |
|---|---|
| ![13 種類の見本から選べる小さな図鑑](media/ja-02-guide.webp) | ![毛色と模様のカスタマイズ画面](media/ja-05-coat.webp) |
| **撮影スタジオ（8 種のしぐさ・透過 PNG・動画）** | **書き出し・共有（Unity / VRM 1.0 / U.N. Avatar）** |
| ![しぐさを止めて撮影できるフォトスタジオ](media/ja-03-studio.webp) | ![Unity・VRM 1.0・U.N. Avatar の書き出し画面](media/ja-04-export.webp) |

---

## よくある質問（FAQ）

### Q1. 別ブラウザーや別端末へ「うちの子」と写真を移すには？
アトリエの「アルバム」→「**バックアップと復元（個人用ZIP）**」（「保存・共有」タブからも開けます）を使います。復元前に件数・重複・競合を確認でき、異常や容量不足時は既存データを壊さず停止します（同じ ZIP を再読込しても重複登録されません）。一羽だけの移動や他人への配布は「設計図」または「共有リンク」を使ってください。

### Q2. 配信・通話や VRChat で使うには？
**配信・通話（U.N. Avatar）**: 「**U.N. Avatar で使う**」で書き出した `.unavatar` を、U.N. Avatar 2.4 以降の窓へドラッグしてください。Unity は要りません。毛並み・耳と尾の揺れ・まばたきと口の動きが入っています。

**VRChat**: Unity プロジェクトへ先に **lilToon** と **VRChat Avatars SDK 3.x** を入れてから、書き出した **人型 `.unitypackage`** の中身をすべてインポートしてください。自動で `HumanoidRig/VRChat.prefab`（`VRCAvatarDescriptor`・耳と尾の `VRCPhysBone`・`Sit` / `Sniff` / `Close Eyes` メニュー・テクスチャ圧縮＆ストリーミング設定済み）が生成されます。長毛種で **lilToon ＋ UAM Fleece** を選んでも、**PC `Good`** 枠内（70,000 三角形以下・Built-in 専用）に収まります。

### Q3. VRM 1.0 で白い毛が白飛びするときや、揺れ・表情の扱いは？
使用するアプリで白飛びするときは、書き出し画面で「**白飛びを抑える**」をオンにしてください（設計図や画面内の毛色は変わりません）。VRM 1.0 には可逆 PNG 圧縮・サムネイル・耳と尾の `VRMC_springBone`・表情プリセット（`blink` / `blinkLeft` / `blinkRight`、`aa`/`ih`/`ou`/`ee`/`oh`、`neutral`/`happy`/`relaxed`/`surprised`、カスタム `lip`/`nostril`）が含まれます。

---

<details>
<summary>保存データの種類と保存先</summary>

| 種類 | 含まれるもの | 主な用途 | 保存先・注意 |
|---|---|---|---|
| **端末内アルバム** | 写真・名前・撮影順・設計図 | 日々の記録・見返し | このブラウザー内（サイトデータ削除で消える） |
| **アルバム ZIP バックアップ** | アルバム用写真（380×236 WebP）・各撮影時の設計図/作者/連絡先・個体 ID・履歴・検査値 | 別端末への移行・個人保管 | 任意のローカル／保管先（撮影スタジオの高解像度 PNG は別保管／上限 1 ZIP 500 枚／候補と編集中データは対象外） |
| **一羽の設計図** | 1 羽の造形・毛色・名前等 | 1 羽ごとの保存・受け渡し | JSON ファイル（写真は含まない） |
| **共有リンク** | 1 羽の造形・名前・入力した作者/連絡先 | SNS やメッセージで共有 | URL フラグメント（サーバー送信なし） |

</details>

<details>
<summary>Unity・VRChat セットアップ詳細（検証環境・注意事項）</summary>

- **検証環境**: Unity 2022.3.22f1 / Built-in Render Pipeline / lilToon 2.3.4 / VRChat Avatars SDK 3.10.6
- **同梱プレハブの使い分け**:
  - `RabbitRig/Rabbit.prefab`: 四足版（同梱の 8 しぐさ用）。
  - `HumanoidRig/Rabbit.prefab`: 素の Unity 人型版（再生中に Animator の `Sit` で四足座り）。
  - `HumanoidRig/VRChat.prefab`: VRChat SDK 3.x 検出時のみ自動生成される VRChat 用プレハブ。
- **Foot IK**: 付属の座り・立ちクリップを別コントローラーで使う場合、各ステートの **Foot IK はオフ** にしてください。
- **UAM Fleece**: Built-in Render Pipeline 専用です。URP/HDRP では自動的に `lilToon` のみへフォールバックします。短毛種（`trunk_wool = 0`）は `UAM Fleece` を選んでも `lilToon` のみで出力されます。
- **超小型個体**: ナキウサギなど肩の高さが **20 cm 未満** になる個体は、VRChat SDK の身長基準に掛かる場合があるため Unity Console の警告を確認してください。
- **VRChat SDK なしの Unity**: 同じ `.unitypackage` でもコンパイルエラーを出さず `RabbitRig` / `HumanoidRig` を使用できます。

</details>

<details>
<summary>ライセンス・アバター利用条件</summary>

- **アプリ本体・同梱 Unity スクリプト・UAM Fleece シェーダー**: [MIT ライセンス](../LICENSE)（再配布時は著作権表示と許諾文を残してください）。
- **公式メーカーで作成したうさぎアバター**: [うさぎアバター利用条件](https://usagi.network/software/usagi-avatar-maker/terms/)（リポジトリ内 [app/avatar-terms.js](../app/avatar-terms.js)、Unity パッケージ内 `UsagiAvatar.txt`）が適用されます。
  - **個人・個人事業**: 収益化を含め **無料**（クレジット・連絡不要）。
  - **法人・団体の活動での利用**: 無料特例を除き **プレミアムライセンス** が必要です（[案内](https://usagi.network/software/usagi-avatar-maker/#premium) ／ [BOOTH](https://usagi-network.booth.pm/items/9466284)）。
- **サードパーティ著作権表示**: [app/THIRD_PARTY_NOTICES.md](../app/THIRD_PARTY_NOTICES.md)

</details>
