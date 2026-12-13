# Asset Sources & Provenance

All character portraits and Mandarin voice lines in Sandrone Chess Coach are sourced from official Genshin Impact Wiki media (no self-generated or procedurally drawn character art, and no generic robotic TTS).

## 1. Character Portraits (`assets/portraits/*.png`)

Sourced from the official Genshin Impact Wiki (Fandom) Sandrone media & Paimon's Paintings sticker set (`256x256`, 8-bit RGBA PNG):

| File | Mood | Genshin Wiki File | Bytes | SHA-256 |
| :--- | :--- | :--- | ---: | :--- |
| `assets/portraits/sandrone_neutral.png` | `Neutral` | `File:Sandrone Icon.png` | 87981 | `816209dc7adeb56768dcec96b5fc0eb2160d26c1159647b970ef34ae96ca9de9` |
| `assets/portraits/sandrone_pleased.png` | `Pleased` | `File:Icon Emoji Paimon's Paintings 51 Sandrone 1.png` | 69397 | `7618dadae7fdce8e3a2441be97988f7b23e4c2c0a644884b23ed9948e9291818` |
| `assets/portraits/sandrone_annoyed.png` | `Annoyed` | `File:Icon Emoji Paimon's Paintings 51 Sandrone 3.png` | 79501 | `407b8ed7885c28db692fdd66bfabe5f54d4849236c2926bc620cd33c0e26202f` |

## 2. Official Chinese Voice References (CV: 洪海天)

Reference audio clips used to condition zero-shot voice cloning were retrieved from the Genshin Impact Wiki (and persisted locally in `assets/refs/{linchpin,piano,good_night}.wav` for live runtime synthesis):

| Mood | Wiki File | Provenance URL | Reference Transcript |
| :--- | :--- | :--- | :--- |
| `neutral` | `VO ZH Sandrone About the Stellar Linchpin.ogg` | `https://genshin-impact.fandom.com/wiki/File:VO_ZH_Sandrone_About_the_Stellar_Linchpin.ogg` (`https://static.wikia.nocookie.net/gensin-impact/images/d/d6/VO_ZH_Sandrone_About_the_Stellar_Linchpin.ogg/revision/latest?cb=20260717194246`) | 挺好的，冰元素很实用。不用烦心大量计算后机体过热的问题了。 |
| `pleased` | `VO ZH Sandrone Chat - Piano.ogg` | `https://genshin-impact.fandom.com/wiki/File:VO_ZH_Sandrone_Chat_-_Piano.ogg` (`https://static.wikia.nocookie.net/gensin-impact/images/0/0e/VO_ZH_Sandrone_Chat_-_Piano.ogg/revision/latest?cb=20260717194257`) | 我喜欢音乐，自学过很多乐器。你不信？哈，要是哪里有钢琴的话，我让你见识见识。 |
| `annoyed` | `VO ZH Sandrone Good Night.ogg` | `https://genshin-impact.fandom.com/wiki/File:VO_ZH_Sandrone_Good_Night.ogg` (`https://static.wikia.nocookie.net/gensin-impact/images/5/5b/VO_ZH_Sandrone_Good_Night.ogg/revision/latest?cb=20260708022040`) | 你去睡吧。我要趁晚上安静没人打扰的时候搞些研究。我没有作息不规律！ |

## 3. Cloned Mandarin Coaching Voicelines (`assets/audio/*.mp3`)

Synthesized by [`scripts/clone_sandrone_voicelines.py`](../scripts/clone_sandrone_voicelines.py) using `F5TTS_v1_Base` (`nfe_step=16`, `speed=1.0`, `seed=42`, `device=cpu`, encoded via `libmp3lame` at `128 kbps`, `24 kHz`, mono):

| ID | Mood | Reference Clip | Duration | Mean / Max Vol | Bytes | SHA-256 |
| :--- | :--- | :--- | ---: | :--- | ---: | :--- |
| `greeting` | `neutral` | `About the Stellar Linchpin` | 8.481s | -16.0 / -0.4 dB | 136749 | `c563476aa8a0756f7cd058e058b4f23d68b117e96b6653d0fd9e8fafb735ba88` |
| `encouraged_best` | `pleased` | `Chat - Piano` | 6.294s | -17.1 / -1.1 dB | 101805 | `66f207eb37026ed214ec67fc6e41245ff66abc5ee73771289d0d64603d18cdf5` |
| `encouraged_good` | `pleased` | `Chat - Piano` | 5.899s | -15.8 / -0.4 dB | 95277 | `8247af5b754c40dee25ab445d343875cad5ab2bd48e95d148b69ce15236d0a64` |
| `encouraged_castle` | `pleased` | `Chat - Piano` | 4.129s | -15.5 / -0.4 dB | 67245 | `0e031bb6b1d10f49b4d4674d93f8390733affa7b828e7a33a7bf973360a227a8` |
| `encouraged_capture` | `pleased` | `Chat - Piano` | 5.110s | -16.5 / -1.0 dB | 82605 | `8d8799604834d537c2888ea245c75bda322f850f6fa89a5f5679c50ebe59fcd8` |
| `encouraged_check` | `pleased` | `Chat - Piano` | 4.523s | -16.7 / -0.6 dB | 73389 | `8aa59955b1a83041e12cc74792dc29d453c66335b8b49b5f237766edd797e431` |
| `discouraged_inaccuracy` | `annoyed` | `Good Night` | 6.358s | -17.9 / -0.4 dB | 102573 | `48f176829cf2cdab57154a4ed95b4b9557d2a82420ed2587d77ca6f4e32126b7` |
| `discouraged_mistake` | `annoyed` | `Good Night` | 6.721s | -16.7 / -0.4 dB | 108717 | `de8c760a60b7399d76be126d706c2450a1496b655b10bc342618952b9205c890` |
| `discouraged_blunder` | `annoyed` | `Good Night` | 6.539s | -18.0 / -1.5 dB | 105645 | `2be5b6313a3bf2e3c67d52b2535ea66c1f4cbeee5eca8a5eb8fffbcf39c78184` |
| `discouraged_missed_mate` | `annoyed` | `Good Night` | 6.177s | -17.4 / -0.4 dB | 99885 | `e6f612fd5350c6cb6754a8060fa9609d4175fd212f49b7977f621fb14ad00a4d` |
| `discouraged_allowed_mate` | `annoyed` | `Good Night` | 6.358s | -17.0 / -0.4 dB | 102573 | `83b6ad92591df92606f57de2f36365526cd75847df6cefc188083b72ea8702d7` |
| `retry_move` | `neutral` | `About the Stellar Linchpin` | 6.134s | -16.1 / -0.4 dB | 99117 | `1878c0b1b92317bb478fdb421ebece1f5e01dcc26a4a5b29468e4258edd181af` |
| `play_anyway` | `annoyed` | `Good Night` | 5.089s | -17.8 / -1.7 dB | 82605 | `0c24ce85ba0a2b77586586d93598c1b55e4e6363a051933e20c7131223341aee` |
| `hint` | `neutral` | `About the Stellar Linchpin` | 5.953s | -16.2 / -0.3 dB | 96429 | `b64ee3293247b3a06204466e4c26e29f6363ce8f491d6dadbf12c71e054ef447` |
| `win` | `pleased` | `Chat - Piano` | 8.257s | -16.5 / -0.8 dB | 133293 | `ac048f6555cfd6cf12f641a926ed1b88bce64fac99c768183f16a576f97d1ec8` |
| `loss` | `annoyed` | `Good Night` | 6.721s | -18.5 / -0.5 dB | 108717 | `1d2b0300cf4fb506ef6ee016903737323f30dcce8cc2a35b75c35b02d71a30c8` |
| `draw` | `neutral` | `About the Stellar Linchpin` | 5.953s | -16.2 / -0.4 dB | 96429 | `b7ae5c836787f35814478501b97e7350b033b781b409905abc92583f872ee7d9` |
| `encouraged_best_2` | `pleased` | `Chat - Piano` | 4.129s | -16.6 / -1.9 dB | 67245 | `4372ce8d4a6b5a1312ba304e6544a632cfbbddadf41154f8fb8e206899c83992` |
| `encouraged_good_2` | `pleased` | `Chat - Piano` | 3.745s | -16.7 / -0.4 dB | 61101 | `4b589ebdde95d5af773fd707b2cd3735c99899d9c7ff699cc0117f91c5e6ae32` |
| `encouraged_good_3` | `pleased` | `Chat - Piano` | 3.350s | -16.2 / -0.9 dB | 54573 | `2a836af8261a9b4aa3f41c0f7e6189fb4f78990c8f1a459562405e48839bae21` |
| `discouraged_inaccuracy_2` | `annoyed` | `Good Night` | 4.001s | -17.5 / -1.2 dB | 64941 | `abd9e38309ccddb67832ff990e2d6d402d6a12b338f2179b39741f3b707cae80` |
| `discouraged_mistake_2` | `annoyed` | `Good Night` | 4.363s | -18.3 / -1.3 dB | 70701 | `5b9c3b0cf4edfb6375f80647e7d8af6dce0b0e190e57797e114db4e7547a396b` |
| `discouraged_blunder_2` | `annoyed` | `Good Night` | 4.182s | -16.1 / -0.3 dB | 68013 | `1b3598430301da2c785ae88857e7fa8e77c087816f5d99062210256f5dee4fb5` |
| `thinking_1` | `neutral` | `About the Stellar Linchpin` | 4.331s | -16.2 / -0.4 dB | 70317 | `bc0571cfdf438643a0ce23044b9488dfc2d1447a1590d13dcb2faf147451a766` |
| `thinking_2` | `neutral` | `About the Stellar Linchpin` | 4.331s | -16.2 / -0.4 dB | 70317 | `ea8b142aad87c1ca255f3aa587e02cb1ee5309a1e4893379b13ceaf6be029a9b` |

## 4. Chess Piece Vectors (`assets/pieces/*.svg`)

12 Chess.com-style bold-outlined chess piece SVGs (`{w,b}{K,Q,R,B,N,P}.svg`) rasterized at runtime via `resvg` in `src/ui/assets.rs`.
