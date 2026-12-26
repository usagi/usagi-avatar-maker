# Usagi Avatar Maker — User Manual

[日本語マニュアル](manual.ja.md) · [Open Web App](https://usagi-avatar-maker.usagi.network/) · [README](../README.md)

---

## Get Started in 3 Steps

1. **Pick and blend a species** — Open the **Field Guide**, start from one of 13 real lagomorph species/breeds, and adjust ears, face, and body proportions (or mix multiple bases and compare saved looks). A rabbit made in an earlier version opens with the body it had; choose **Meet the new body** under **Samples** to give it the current one.
2. **Style coat & capture photos** — Dress a domestic rabbit in one of 17 real coat colors, solid or broken (patches on white), with one click. Open **Back & sides** and tap the rabbit to add a spot, then drag its ring to move or resize it. Tune summer/winter coats and markings, then pause any of 8 motions in the photo studio to save transparent PNGs, or save the whole motion as an MP4 video.
3. **Save or export** — Click **Share** to export **VRM 1.0**, **Unity (incl. VRChat)**, **U.N. Avatar**, a single-rabbit **design file**, or a **share link**.

---

## Interface Overview

| Field Guide (13 species & blending) | Coat & Markings (summer / winter) |
|---|---|
| ![Field Guide with 13 real species presets](media/en-02-guide.webp) | ![Coat colors and markings editor](media/en-05-coat.webp) |
| **Photo Studio (8 motions, transparent PNG, video)** | **Share & Export (Unity / VRM 1.0 / U.N. Avatar)** |
| ![Photo studio capturing ear wash motion](media/en-03-studio.webp) | ![Unity, VRM 1.0 and U.N. Avatar export page](media/en-04-export.webp) |

---

## FAQ

### Q1. How do I move my rabbits and photos to another browser or device?
Open **Studio → Album → Backup and restore (personal ZIP)** (also reachable from the **Share** tab). Restore previews counts, duplicates, and conflicts before writing, and stops safely without touching existing data if anything is invalid or storage runs out (importing the same ZIP twice adds 0 duplicates). For a single rabbit or sharing with someone else, use a design file or share link instead.

### Q2. How do I use my rabbit in streams, calls, or VRChat?
**Streams and calls (U.N. Avatar)**: Export it with **Use in U.N. Avatar** and drag the `.unavatar` file into U.N. Avatar 2.4 or later. Unity is not needed. The file carries the fur, swaying ears and tail, blinking, and mouth movement.

**VRChat**: Install **lilToon** and **VRChat Avatars SDK 3.x** in your Unity project first, then import the entire **Humanoid `.unitypackage`**. It automatically creates `HumanoidRig/VRChat.prefab` with `VRCAvatarDescriptor`, ear/tail `VRCPhysBone`, `Sit` / `Sniff` / `Close Eyes` menu toggles, and compressed streaming textures. Even with **lilToon + UAM Fleece** enabled on long-haired rabbits, the avatar stays within the **PC `Good`** polygon limit (≤ 70,000 triangles, Built-in pipeline only).

### Q3. What if white fur looks blown out in VRM 1.0, and what springs/expressions are included?
Turn on **Protect highlights** on the VRM export step (it only adjusts exported textures, leaving your design and studio colors untouched). VRM 1.0 exports include lossless PNG compression, an embedded thumbnail, `VRMC_springBone` for ears and tail, and expressions (`blink` / `blinkLeft` / `blinkRight`, lip-sync `aa`/`ih`/`ou`/`ee`/`oh`, `neutral`/`happy`/`relaxed`/`surprised`, plus custom `lip`/`nostril`).

---

<details>
<summary>Storage types & where data lives</summary>

| Type | Contents | Best for | Storage & notes |
|---|---|---|---|
| **Browser album** | Photos, names, order, designs | Everyday browsing | Local to this browser (cleared if site data is wiped) |
| **Album ZIP backup** | Album portraits (380×236 WebP), saved design/creator/contact per photo, IDs, history, checksums | Moving devices / personal backup | Any folder you pick (high-res Photo Studio PNGs are saved separately; 500 photos per ZIP limit; excludes saved looks & unsaved edits) |
| **Design file** | One rabbit's shape, coat, name, etc. | Saving or sending one rabbit | Local JSON file (no photos) |
| **Share link** | One rabbit's design, name, entered creator info | Sharing via chat or social media | URL fragment (no app server involved) |

</details>

<details>
<summary>Unity & VRChat setup details (tested environment & notes)</summary>

- **Tested environment**: Unity 2022.3.22f1, Built-in Render Pipeline, lilToon 2.3.4, VRChat Avatars SDK 3.10.6.
- **Included prefabs**:
  - `RabbitRig/Rabbit.prefab`: Quadruped with all 8 included motions.
  - `HumanoidRig/Rabbit.prefab`: Plain Unity Humanoid (toggle `Sit` in Animator Parameters to sit on four feet).
  - `HumanoidRig/VRChat.prefab`: Auto-generated when VRChat Avatars SDK 3.x is detected.
- **Foot IK**: Keep **Foot IK off** if you reuse the included sit/stand clips in another Animator Controller.
- **UAM Fleece**: Built-in Render Pipeline only; automatically falls back to `lilToon` in URP/HDRP. Short-haired rabbits (`trunk_wool = 0`) always render with `lilToon` only.
- **Very small individuals**: Rabbits/pikas with shoulder height **under 20 cm** may trigger VRChat's minimum height check — watch for the Unity Console warning.
- **Unity without VRChat SDK**: The same `.unitypackage` compiles cleanly with no VRChat SDK required.

</details>

<details>
<summary>License & Avatar Terms</summary>

- **Application code, bundled Unity scripts, and UAM Fleece shader**: [MIT License](../LICENSE). Retain copyright and permission notices when redistributing.
- **Rabbits created with the official maker**: Covered by the [Rabbit Avatar Terms of Use](https://usagi.network/software/usagi-avatar-maker/en/terms/) (also in [app/avatar-terms.js](../app/avatar-terms.js) and `UsagiAvatar.txt` inside Unity packages).
  - **Individuals & sole proprietors**: Free, including commercial use (no credit or notice required).
  - **Organizations**: Some qualify for free use; others require a [Premium License](https://usagi.network/software/usagi-avatar-maker/en/#premium) ([BOOTH — Japanese listing](https://usagi-network.booth.pm/items/9466284)).
  - The English translation is provided for reference; **the Japanese original prevails**.
- **Third-party notices**: [app/THIRD_PARTY_NOTICES.md](../app/THIRD_PARTY_NOTICES.md)

</details>
