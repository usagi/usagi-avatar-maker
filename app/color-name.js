const swatches = [
  ["黒",0x000000], ["濃い灰色",0x444444], ["灰色",0x888888], ["薄い灰色",0xcccccc], ["白",0xffffff],
  ["茶色",0x815635], ["ベージュ",0xd4b995], ["赤",0xd82f37], ["ピンク",0xff91bd],
  ["オレンジ",0xf39139], ["黄色",0xf4da39], ["黄緑",0xa5c949], ["緑",0x348655],
  ["青緑",0x269993], ["水色",0x83c9ec], ["青",0x386bd2], ["紺",0x263860], ["紫",0x935bb3]
];

export function nearestColorName(hex) {
  const rgb = parseInt(hex.slice(1), 16);
  const r = rgb >> 16, g = (rgb >> 8) & 255, b = rgb & 255;
  let nearest, minimum = Infinity;
  for (const [name, sample] of swatches) {
    const sr = sample >> 16;
    const redMean = (r + sr) / 512;
    const distance = (2 + redMean) * (r - sr) ** 2 +
      4 * (g - ((sample >> 8) & 255)) ** 2 + (3 - redMean) * (b - (sample & 255)) ** 2;
    if (distance < minimum) {
      minimum = distance;
      nearest = name;
    }
  }
  return nearest;
}
