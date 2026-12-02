# Reading catalog

Catalog version 2 prioritizes sustained reading, clear letterforms and the app's current languages: Japanese, English, Simplified Chinese, Traditional Chinese, Korean, French and Spanish.
Regular (400) and bold (700) are included; supported Google Fonts families also retain italic styles.
The catalog fetches complete upstream assets without per-document text subsetting.

| Class | Families | Intended coverage |
| --- | --- | --- |
| Sans-serif | IBM Plex Sans, Noto Sans, Source Sans 3 | Latin text, including French and Spanish; additional Greek/Cyrillic coverage varies by family |
| Sans-serif | IBM Plex Sans JP, M PLUS 1, Noto Sans JP | Japanese and Latin text |
| Sans-serif | IBM Plex Sans KR, Noto Sans KR | Korean and Latin text |
| Sans-serif | Noto Sans SC, Noto Sans TC | Simplified and Traditional Chinese regional forms |
| Serif | IBM Plex Serif, Literata, Noto Serif, Source Serif 4 | Long-form Latin reading, including French and Spanish |
| Serif | Noto Serif JP, Noto Serif SC, Noto Serif TC, Noto Serif KR | Japanese, Simplified Chinese, Traditional Chinese and Korean regional forms |
| Monospace | IBM Plex Mono, JetBrains Mono, Noto Sans Mono, Source Code Pro | Code and Latin text; Greek/Cyrillic coverage varies by family |
| Monospace | M PLUS 1 Code | Japanese and Latin code/text |
| Monospace | Sarasa Mono J, Sarasa Mono SC, Sarasa Mono TC, Sarasa Mono K | CJK code/text with Japanese, Simplified Chinese, Traditional Chinese and Korean regional forms |

Hachi Maru Pop and other decorative, display-oriented or overlapping choices from the earlier catalog are removed.
This selection is an editorial reading preference, not a claim that every reader prefers the same face.
Serif fonts declare a `serif` fallback, sans-serif fonts declare `sans-serif`, and monospace fonts declare `monospace`.
No individual font is presented as covering every supported language.

Google Fonts family coverage is checked against its [pinned metadata](https://github.com/google/fonts/tree/38f49ace70adb7c6cfa5953562eba3fd59a01cb7/ofl) and the actual downloaded WOFF2 character maps.
[Sarasa](https://github.com/be5invis/Sarasa-Gothic/tree/7e4d1074d586870d64d8a8486b65d31bcb6b3b3d) combines Iosevka with Source Han Sans for the Mono variants and defines separate regional orthographies.
The registry uses release 1.0.44 and preserves its original license, archive checksums, original TTF hashes, conversion tool version and final WOFF2 hashes.
Acceptance checks actual Japanese, Simplified Chinese, Traditional Chinese, Korean, French and Spanish characters and verifies Sarasa's Latin versus CJK advance widths.
