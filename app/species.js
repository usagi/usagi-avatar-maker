// The species and breeds a rabbit can be mixed from, in the order of the weights the
// generator takes. Written from app/src/species.rs by its test; change it there.
export const coats = ["winter", "summer", "northern-summer", "blue-winter", "early-autumn", "early-spring", "start-autumn", "start-spring", "late-autumn", "late-spring"];
export const species = [
  {id: "lepus-arcticus", version: 1, name: "ホッキョクウサギ", latin: "Lepus arcticus", breed: false, cite: "Lagomorphs pp. 165–166", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#f3efe2", coats: ["northern-summer", "early-autumn", "early-spring"]},
  {id: "lepus-timidus", version: 1, name: "ユキウサギ", latin: "Lepus timidus", breed: false, cite: "Lagomorphs pp. 212–213", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#c9a57c", coats: ["blue-winter", "early-autumn", "early-spring"]},
  {id: "netherland-dwarf", version: 2, name: "ネザーランドドワーフ", latin: "Oryctolagus cuniculus", breed: true, cite: "RCNZ 品種標準", url: "https://rabbitcouncil.co.nz/rabbit-breeds/netherland-dwarf", swatch: "#e3b34f", coats: []},
  {id: "french-angora", version: 1, name: "フレンチアンゴラ", latin: "Oryctolagus cuniculus", breed: true, cite: "NARBC 品種解説", url: "https://nationalangorarabbitbreeders.com/french-angora-rabbits.php", swatch: "#c5d3d6", coats: []},
  {id: "pentalagus-furnessi", version: 1, name: "アマミノクロウサギ", latin: "Pentalagus furnessi", breed: false, cite: "Lagomorphs pp. 104–105", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#7b6455", coats: []},
  {id: "lepus-americanus", version: 1, name: "カンジキウサギ", latin: "Lepus americanus", breed: false, cite: "Lagomorphs p. 163", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#a9b98a", coats: ["early-autumn", "early-spring"]},
  {id: "lepus-brachyurus", version: 1, name: "ニホンノウサギ", latin: "Lepus brachyurus", breed: false, cite: "Lagomorphs pp. 168–169", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#a5814f", coats: ["early-autumn", "early-spring"]},
  {id: "holland-lop", version: 2, name: "ホーランドロップ", latin: "Oryctolagus cuniculus", breed: true, cite: "HLRSC 審査の手引き", url: "https://www.hlrsc.org/articles1/judging-holland-lops", swatch: "#c98f5a", coats: []},
  {id: "ochotona-princeps", version: 1, name: "アメリカナキウサギ", latin: "Ochotona princeps", breed: false, cite: "Young ほか 2014（四肢の骨）、Howell 1919（頭骨）", url: "https://doi.org/10.1111/joa.12220", swatch: "#a8845c", coats: []},
  {id: "dutch", version: 1, name: "ダッチ", latin: "Oryctolagus cuniculus", breed: true, cite: "RCNZ 品種標準", url: "https://rabbitcouncil.co.nz/rabbit-breeds/dutch", swatch: "#2a2526", coats: []},
  {id: "mini-rex", version: 1, name: "ミニレッキス", latin: "Oryctolagus cuniculus", breed: true, cite: "RCNZ 品種標準", url: "https://rabbitcouncil.co.nz/rabbit-breeds/mini-rex", swatch: "#6b4630", coats: []},
  {id: "lionhead", version: 1, name: "ライオンヘッド", latin: "Oryctolagus cuniculus", breed: true, cite: "ZDRK 品種標準の解説", url: "https://www.kaninchenrassen.info/kaninchen-bilder/rassekarte/L%C3%B6wenk%C3%B6pfchen%20rh%C3%B6nfarbig%20-kaninchenrassen.pdf", swatch: "#c98a4e", coats: []},
  {id: "oryctolagus-cuniculus", version: 1, name: "アナウサギ", latin: "Oryctolagus cuniculus", breed: false, cite: "Handbook of the Mammals of the World 6", url: "https://zenodo.org/records/6628185", swatch: "#8a735c", coats: []},
];
/** Bodies that a later version replaced. Their weights follow those of the samples. */
export const former = [
  {id: "netherland-dwarf", version: 1, name: "ネザーランドドワーフ", latin: "Oryctolagus cuniculus", breed: true, cite: "RCNZ 品種標準", url: "https://rabbitcouncil.co.nz/rabbit-breeds/netherland-dwarf", swatch: "#e3b34f", coats: []},
  {id: "holland-lop", version: 1, name: "ホーランドロップ", latin: "Oryctolagus cuniculus", breed: true, cite: "HLRSC 審査の手引き", url: "https://www.hlrsc.org/articles1/judging-holland-lops", swatch: "#c98f5a", coats: []},
];
/** The coat varieties of domestic rabbits, in the order of their numbers (app/varieties.json). */
export const varieties = [
  {id: "orange", name: "オレンジ", swatch: ["#e09a55", "#f7e6cd"]},
  {id: "fawn", name: "フォーン", swatch: ["#e8cda4", "#faf1e2"]},
  {id: "chestnut", name: "チェスナット", swatch: ["#7d5a3c", "#b98a5c", "#f3ead9"]},
  {id: "opal", name: "オパール", swatch: ["#8f8a8c", "#cbb193", "#f4eee4"]},
  {id: "chinchilla", name: "チンチラ", swatch: ["#77777b", "#a9a9ad", "#f2f1ee"]},
  {id: "black", name: "ブラック", swatch: ["#241f1f"]},
  {id: "blue", name: "ブルー", swatch: ["#676e7b"]},
  {id: "chocolate", name: "チョコレート", swatch: ["#59382a"]},
  {id: "lilac", name: "ライラック", swatch: ["#a39698"]},
  {id: "black-otter", name: "ブラックオター", swatch: ["#241f1f", "#c48f5c", "#f6ecdb"]},
  {id: "siamese-sable", name: "サイアミーズセーブル", swatch: ["#5b463a", "#a18873", "#2f221c"]},
  {id: "sable-point", name: "セーブルポイント", swatch: ["#efdcc0", "#4a362c"]},
  {id: "black-tortoise", name: "ブラックトータス", swatch: ["#cf8a4e", "#6b5140", "#352a25"]},
  {id: "blue-tortoise", name: "ブルートータス", swatch: ["#dcb58a", "#94857e", "#686a73"]},
  {id: "himalayan", name: "ヒマラヤン", swatch: ["#fbf8f1", "#2b2321"]},
  {id: "ruby-eyed-white", name: "ルビーアイドホワイト", swatch: ["#fdfbf6", "#d9474f"]},
  {id: "blue-eyed-white", name: "ブルーアイドホワイト", swatch: ["#fdfbf6", "#6da7dc"]},
];
