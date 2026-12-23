// One edition for the reader, portable designs, model exports and print.
// Preserve published editions when adding a new one. A missing ID means a legacy design.
export const termsVersion = "1.0";
// The app site serves this edition as a file. Models point to it, so later releases keep it in place.
export const termsUrl = "https://usagi-avatar-maker.usagi.network/usagi-terms-" + termsVersion + ".txt";
export const termsTitle = "うさぎアバター利用条件";
export const edition = "第" + termsVersion + "版　｜　初版公開日から適用";
export const sections = [
  ["この条件が対象とするもの",
   "公式の「うさぎアバターメーカー」で作ったうさぎについて、USAGI.NETWORK が許諾できる範囲で以下の利用を認めます。設計図、3Dモデル、撮影した画像・映像と、それらを改変した作品が対象です。アプリのソースコードには別途 MIT ライセンスが適用されます。"],
  ["個人の方は無料です",
   "個人事業の方も含みます。改変、配合、共有、再配布、配信や動画の収益化、同人活動、広告、グッズの制作・販売、自分で作ったうさぎの販売ができます。クレジット表記・利用報告は不要です。"],
  ["法人・団体の方へ",
   "どなたでも無料で試用・作成・保存・無償の受け渡しができます。法人・団体の活動での利用（公式SNSへの掲載、広告、受託制作など）には、うさぎアバター プレミアムライセンスが必要です。非営利の団体や同人サークルも含みます。所属する方の私的な利用は無料です。"],
  ["プレミアムライセンス",
   "1回の購入で1法人・団体に、個人と同じ範囲の利用を無期限で許諾します。組織内の人数、羽数、作品数に制限はなく、更新料はかかりません。今後の同メーカーの更新版も対象です。他の法人・団体には譲渡できません。担当者が代理購入でき、購入記録が許諾の証明になります。"],
  ["次の施設・団体は無料です",
   "動物園、水族館、博物館、科学館、学校、大学、研究機関、動物病院・獣医療機関、うさぎの保護や福祉のために活動する団体は、購入せずに個人と同じ範囲で利用できます。"],
  ["受け取ったうさぎと第三者の権利",
   "作った方との約束を守り、受け取ったうさぎを販売するときは作者の許可を得てください。第三者の作品や商標などの権利をこの条件で許諾することはできません。VRMに設定された許諾はそのまま有効です。プレミアムと無料特例は当方の権利についての追加許諾です。"],
  ["禁止すること",
   "実在する人や団体へのなりすまし、誹謗中傷、差別、嫌がらせ、第三者の権利を侵害する利用、選挙運動・政治的宣伝・宗教的勧誘への利用を禁止します。性的・暴力的な表現は利用者の判断と責任で、法令や利用する場のルールを守ってください。"],
  ["保証と責任",
   "うさぎと書き出したファイルは現状のまま提供します。特定の目的への適合や、すべてのアプリ・環境での動作は保証しません。当方の軽い過失によって生じた損害については、法令で認められる範囲で責任を負いません。故意または重大な過失による責任は、この条件では制限しません。"],
  ["条件の改定",
   "この条件は改定することがあります。すでに作ったうさぎには、ファイルに記録された版の条件が引き続き適用され、受けた許諾がさかのぼって狭まることはありません。"],
  ["作者からのお願い",
   "誰かを不幸にしたり、誰かの幸せを奪ったりするために、このうさぎを使わないでください。あなたのうさぎが、あなたや、あなたの大切な人を幸せにしてくれたら嬉しいです。"]
];
export const usageTerms = [termsTitle, edition, ...sections.map(([title,body])=>title+"\n"+body),
  "USAGI.NETWORK　https://usagi.network/"].join("\n\n")+"\n";

// Informational translation of the Japanese edition. Keep the canonical text in all exports.
export const englishTerms = `Rabbit Avatar Terms of Use

Version 1.0 · Effective from the initial public release
English translation for reference. The Japanese original prevails in case of discrepancies.

Scope
USAGI.NETWORK permits the following uses of rabbits created with the official Usagi Avatar Maker, to the extent that we can grant these rights. These terms cover designs, 3D models, photos, videos and modified works based on them. The application source code is separately licensed under the MIT License.

Free for individuals
This includes sole proprietors. You may modify, combine, share and redistribute rabbits, monetize streams and videos, engage in fan activities, advertise, make and sell merchandise, and sell rabbits you created. No attribution or usage report is required.

Companies and organizations
Everyone may try the maker, create and save rabbits, and give them to others free of charge. Use for an organization’s activities, including official social media, advertising and commissioned work, requires a Rabbit Avatar Premium License unless exempt below. This includes nonprofit groups and fan circles. Personal use by members is free.

Premium License
One purchase grants one company or organization the same scope of use as an individual, indefinitely. There are no limits on people, rabbits or works, and no renewal fees. Future updates to this maker are included. The license cannot be transferred to another organization. A representative may purchase on the organization’s behalf. The purchase record is proof of permission.

Exempt institutions and organizations
Zoos, aquariums, museums, science centers, schools, universities, research institutions, animal hospitals, veterinary facilities and groups working for rabbit protection or welfare may use rabbits on the same terms as individuals without buying a license.

Rabbits you receive and third-party rights
Honor agreements with the creator and obtain their permission before selling a rabbit you received. These terms cannot grant rights to third-party works, trademarks or other rights. Permissions set in a VRM remain in effect. Premium and exempt uses are additional permissions covering our rights only.

Prohibited uses
Do not impersonate real people or organizations, defame, discriminate, harass, infringe third-party rights, or use the rabbits for election campaigns, political propaganda or religious solicitation. Sexual or violent expression is at your own discretion and responsibility. Follow applicable laws and the rules of the service or venue you use.

Warranty and liability
Rabbits and exported files are provided as is. We do not guarantee fitness for a particular purpose or operation in every app or environment. To the extent permitted by law, we are not liable for damage caused by our slight negligence. These terms do not limit liability for intent or gross negligence.

Changes to these terms
We may revise these terms. Rabbits already created remain under the edition recorded in their files, and permissions already granted are not narrowed retroactively.

A request from the creator
Please don’t use these rabbits to make someone unhappy or take away their happiness. I hope your rabbit brings joy to you and the people you love.

USAGI.NETWORK　https://usagi.network/
`;
