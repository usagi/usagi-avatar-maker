// The species and breeds a rabbit can be mixed from, in the order of the weights the
// generator takes. Written from app/src/species.rs by its test; change it there.
export const coats = ["winter", "summer", "northern-summer", "blue-winter", "early-autumn", "early-spring", "start-autumn", "start-spring", "late-autumn", "late-spring"];
export const species = [
  {id: "lepus-arcticus", name: "ホッキョクウサギ", latin: "Lepus arcticus", breed: false, cite: "Lagomorphs pp. 165–166", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#f3efe2", coats: ["northern-summer", "early-autumn", "early-spring"]},
  {id: "lepus-timidus", name: "ユキウサギ", latin: "Lepus timidus", breed: false, cite: "Lagomorphs pp. 212–213", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#c9a57c", coats: ["blue-winter", "early-autumn", "early-spring"]},
  {id: "netherland-dwarf", name: "ネザーランドドワーフ", latin: "Oryctolagus cuniculus", breed: true, cite: "RCNZ 品種標準", url: "https://rabbitcouncil.co.nz/rabbit-breeds/netherland-dwarf", swatch: "#e3b34f", coats: []},
  {id: "french-angora", name: "フレンチアンゴラ", latin: "Oryctolagus cuniculus", breed: true, cite: "NARBC 品種解説", url: "https://nationalangorarabbitbreeders.com/french-angora-rabbits.php", swatch: "#c5d3d6", coats: []},
  {id: "pentalagus-furnessi", name: "アマミノクロウサギ", latin: "Pentalagus furnessi", breed: false, cite: "Lagomorphs pp. 104–105", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#7b6455", coats: []},
  {id: "lepus-americanus", name: "カンジキウサギ", latin: "Lepus americanus", breed: false, cite: "Lagomorphs p. 163", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#a9b98a", coats: ["early-autumn", "early-spring"]},
  {id: "lepus-brachyurus", name: "ニホンノウサギ", latin: "Lepus brachyurus", breed: false, cite: "Lagomorphs pp. 168–169", url: "https://www.press.jhu.edu/books/title/10847/lagomorphs", swatch: "#a5814f", coats: ["early-autumn", "early-spring"]},
  {id: "holland-lop", name: "ホーランドロップ", latin: "Oryctolagus cuniculus", breed: true, cite: "HLRSC 審査の手引き", url: "https://www.hlrsc.org/articles1/judging-holland-lops", swatch: "#c98f5a", coats: []},
  {id: "ochotona-princeps", name: "アメリカナキウサギ", latin: "Ochotona princeps", breed: false, cite: "Young ほか 2014（四肢の骨）、Howell 1919（頭骨）", url: "https://doi.org/10.1111/joa.12220", swatch: "#a8845c", coats: []},
];
