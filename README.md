# うさぎアバターメーカー

[English](#usagi-avatar-maker)　｜　初回はブラウザーの言語に合わせて日本語または英語で開きます。画面上部からいつでも変更できます。

実在のうさぎの種・品種を見本に、好みの一羽を作る Web アプリです。種を選び、パラメーターを調整し、複数の種や他の人が作った一羽を混ぜて、そこからさらに調整できます。Rust/WASM と WebGPU で動く、サーバーを必要としないアプリです。

Unity 四足版と人型版は Unity 2022.3.22f1 の Built-in Render Pipeline と lilToon 2.3.4 で検証しています。人型版の HumanoidRig / Rabbit.prefab は再生中に Animator の Parameters で Sit をオンにすると座り、オフにすると立ちます。付属のクリップを別のコントローラーで使う場合も、各ステートの Foot IK はオフにしてください。しぐさ8種は同梱の RabbitRig / Rabbit.prefab 用です。

VRM 1.0 は立ち姿で、毛並みを色と形で表現します。初期設定では元の毛色で書き出します。使用するアプリで白い毛の陰影が飛ぶ場合は「白飛びを抑える」をオンにしてください。設計図やアプリ内の毛色は変わりません。

![ホーランドロップの作例](app/samples/holland-lop.jpg)

[アプリを開く](https://usagi-avatar-maker.usagi.network/) ｜ [公式紹介](https://usagi.network/software/usagi-avatar-maker/) ｜ [利用条件](https://usagi.network/software/usagi-avatar-maker/terms/) ｜ [プレミアム](https://usagi.network/software/usagi-avatar-maker/#premium)

## 一羽を作って、また会う

小さな図鑑から見本を選び、耳や顔つき、毛色や模様を変えてみてください。候補を見比べて好きなところを組み合わせたり、しぐさを止めて写真を撮ったりできます。

アルバムと候補はこのブラウザーに保存されます。サイトデータを消す前や別の端末へ移るときは、残したい一羽ごとに設計図を保存してください。写真は別途 PNG で保存できます。共有リンクには一羽の名前や造形が含まれます。

## Unity で使う

先に Unity プロジェクトへ lilToon を導入します。メーカーの「保存・共有」で Unity の形式を選び、「次へ」で被毛を選んでください。

- **lilToon のみ** が標準です。
- **lilToon ＋ UAM Fleece** は長毛の四足版に毛束を足します。Built-in Render Pipeline 専用です。人型を選んだ場合は付属の四足版が対象です。

保存した .unitypackage の中身をすべてインポートすると、RabbitRig/Rabbit.prefab が生成されます。UAM Fleece の追加インストールは不要です。

同梱の Unity エディター用スクリプトと UAM Fleece シェーダーは MIT ライセンスです。再配布時は各ファイル内の著作権表示と許諾文を残してください。アバター自体には UsagiAvatar.txt の利用条件が適用されます。

## 動かす

Rust、wasm32-unknown-unknown ターゲット、wasm-pack 0.15.0、Node.js 24 を使います。空の出力先が必要です。以前の dist がある場合は先に別名で保管してください。

~~~sh
rustup target add wasm32-unknown-unknown
node app/build-site.mjs
python -m http.server 18760 --bind 127.0.0.1 --directory dist
~~~

WebGPU 対応ブラウザーで http://127.0.0.1:18760/ を開きます。静的サイトには dist の中身だけを配置します。

## ソースの歩き方

| 読みたいこと | ファイル |
|---|---|
| 図鑑と編集画面 | [field-guide.js](app/field-guide.js)、[atelier.js](app/atelier.js) |
| 造形と描画 | [model.rs](app/src/model.rs)、[lib.rs](app/src/lib.rs) |
| 保存と共有 | [album.js](app/album.js)、[avatar-data.js](app/avatar-data.js) |
| 初回表示と配布 | [bake-first.mjs](app/bake-first.mjs)、[build-site.mjs](app/build-site.mjs) |

## 資料について

形と毛は、書籍・論文・標本・生体写真の観察をもとに作っています。出典は [research/SOURCES.md](research/SOURCES.md) にまとめています。資料そのものは再配布しません。

## ライセンス

アプリのソースコードは [MIT](LICENSE) です。公式メーカーで作成したうさぎには[うさぎアバター利用条件](app/avatar-terms.js)があります。個人・個人事業は収益化も無料です。法人・団体の活動での利用には、無料特例を除きプレミアムライセンスが必要です。

配布サイトに含まれるライブラリの著作権表示とライセンスは [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md) にあります。依存を更新したら [unpm-gate](https://crates.io/crates/unpm-build) で作り直します。

~~~sh
cargo install unpm-build --version 1.2.0 --no-default-features --features gate --bin unpm-gate --locked
unpm-gate run --config app/unpm-gate.json --write
~~~

# Usagi Avatar Maker

[日本語](#うさぎアバターメーカー)

Create a rabbit in your browser using nine real species and breeds as starting points. The maker uses Rust, WebAssembly and WebGPU. No account or application server is required.

The studio opens in Japanese for Japanese browsers and English otherwise. Use the language menu at the top to switch without losing your place. This preference stays in your browser. Shared links do not change the recipient’s language.

[Open the maker](https://usagi-avatar-maker.usagi.network/) · [Overview](https://usagi.network/software/usagi-avatar-maker/en/) · [Terms](https://usagi.network/software/usagi-avatar-maker/en/terms/) · [Premium License](https://usagi.network/software/usagi-avatar-maker/en/#premium)

## Create and revisit

Start with the field guide. Borrow a pair of ears, try a different face or give your rabbit a white blaze. Save looks to compare them, combine your favorite traits, then pause a motion to take a portrait.

Your album and saved looks are stored locally in this browser. Before moving to another device or clearing site data, use Share to save a design for each rabbit. Save photos separately as PNGs. Shared links include the design, name and any creator and contact information you enter.

## Unity and VRM

For Unity, install lilToon first. Under Share, choose quadruped or humanoid, then Next. The default is lilToon only. The optional UAM Fleece adds fur tufts to long-haired quadrupeds in the Built-in Render Pipeline. In the humanoid package it applies to the included quadruped only. Import the whole package. No separate Fleece installation is needed.

Tested with Unity 2022.3.22f1, Built-in Render Pipeline and lilToon 2.3.4. Use RabbitRig/Rabbit.prefab for the eight motions. For HumanoidRig/Rabbit.prefab, toggle Sit in Animator Parameters during playback. Keep Foot IK off when using the included sit and stand clips in another controller.

VRM 1.0 exports an upright rabbit with fur represented by shape and color. Original colors are the default. Try Protect highlights if white fur loses detail in your viewer. This affects the exported textures only.

## Run locally

Use Rust, wasm-pack 0.15.0 and Node.js 24. Keep any previous dist directory under a different name before building.

~~~sh
rustup target add wasm32-unknown-unknown
node app/build-site.mjs
python -m http.server 18760 --bind 127.0.0.1 --directory dist
~~~

Open http://127.0.0.1:18760/ in a WebGPU browser. Deploy only the contents of dist to a static host.

## Source and credits

Start with [the field guide](app/field-guide.js), [studio](app/atelier.js), [model](app/src/model.rs), [renderer](app/src/lib.rs), [album](app/album.js), [design format](app/avatar-data.js), [languages](app/language.js) and [site builder](app/build-site.mjs). See [field guide sources](research/SOURCES.md) for references. The reference materials themselves are not distributed.

## License

The application code, bundled Unity editor scripts and UAM Fleece shader are [MIT licensed](LICENSE). Retain the copyright and permission notices when redistributing them. Rabbits made with the official maker are covered by the [Rabbit Avatar Terms of Use](app/avatar-terms.js), also included in UsagiAvatar.txt in Unity packages. Individuals and sole proprietors can monetize for free. Organizations need a Premium License unless exempt. The English translation is provided for reference. The Japanese original prevails.

Copyright notices and licenses for the libraries on the site are in [THIRD_PARTY_NOTICES.md](app/THIRD_PARTY_NOTICES.md).
