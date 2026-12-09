# Test texts

Clean Thai texts for `tests/corpus.rs`. The tests break them on purpose, the way real text goes wrong, and check that the crate puts every line back exactly.

| File | What it is | Source |
| --- | --- | --- |
| `nirat-phu-khao-thong.txt` | นิราศภูเขาทอง by Sunthorn Phu (1786–1855), one half-verse per line, 351 lines | Public domain. Transcription from Thai Wikisource, https://th.wikisource.org/wiki/นิราศภูเขาทอง, with the page markup removed |
| `modern-sentences.txt` | 40 everyday sentences covering every tone mark, sara am (ำ), silent marks (์), mai tai khu (็) and ฤ | Written for these tests |
