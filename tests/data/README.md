# Test texts (Public Domain / CC0 · Layer 1)

Clean Thai texts for `tests/corpus.rs` and `tests/speed.rs`. Every file here is 100% Public Domain or CC0 and passes `thai-tidy` (`Options::encoding_only()`) with **0 findings**, so tests can inject controlled faults and verify exact round-trip repair and speed across diverse genres.

| File | Size | What it is | License & Source |
| --- | ---: | --- | --- |
| `nirat-phu-khao-thong.txt` | ~27.5 KB | นิราศภูเขาทอง by Sunthorn Phu (1786–1855), 351 lines | Public Domain · Thai Wikisource (`th.wikisource.org/wiki/นิราศภูเขาทอง`) |
| `modern-sentences.txt` | ~3.9 KB | 40 everyday modern sentences covering tone marks, `ำ`, `์`, `็`, `ฤ` | CC0 · Written for these tests |
| `thai-laws-pd.txt` | ~159.9 KB | Excerpts from Thai legislation (Constitution, Drug Act, Public Health Act, etc.) | No copyright (Thai Copyright Act B.E. 2537 §7) · Thai Wikisource |
| `classical-prose-pd.txt` | ~159.9 KB | Excerpts from classical Thai literature, chronicles, and Pali-Thai prose | Public Domain · Thai Wikisource |
| `subtitles-dialogue-cc0.srt` | ~4.4 KB | Thai `.srt` subtitle & modern dialogue samples (timestamps, quotes, `ๆ`, `ฯลฯ`, AM/PM, `ฤๅ`) | CC0 · Written for these tests |

Total size: **~355.6 KB** across 5 genres (poetry, legal, classical prose, subtitles/dialogue, modern sentences).
