# S2.2.5's one shot, read again on the record

| metric | layer | exp-0005 | exp-0006 |
|---|---|---:|---:|
| episodes | census | 16 | 13 |
| instances | census | 16 | 13 |
| calls | census | 49 | 39 |
| calls.failed | census | 0/49 (0.0) | 0/39 (0.0) |
| tokens.prompt | census | 481082 | 451024 |
| tokens.generated | census | 75908 | 44791 |
| tokens.thinking | census | 0 | 0 |
| stop.end-of-turn | census | 44/49 (0.898) | 36/39 (0.9231) |
| stop.max-tokens | census | 5/49 (0.102) | 3/39 (0.0769) |
| stop.context-full | census | 0/49 (0.0) | 0/39 (0.0) |
| stop.loop | census | 0/49 (0.0) | 0/39 (0.0) |
| wall.model | census | n/a | n/a |
| kernel.questions | census | 62 | 51 |
| kernel.faults | census | 0 | 0 |
| kernel.saturations | census | 58 | 40 |
| kernel.facts | census | 3 | 1 |
| programs.complete | census | 16/16 (1.0) | 13/13 (1.0) |
| outcome.invalid | census | 1/16 (0.0625) | 4/13 (0.3077) |
| outcome.flagged | census | 0/16 (0.0) | 0/13 (0.0) |
| outcome.not-decided | census | 0/16 (0.0) | 0/13 (0.0) |
| outcome.inconsistent | census | 3/16 (0.1875) | 1/13 (0.0769) |
| outcome.incomplete | census | 0/16 (0.0) | 0/13 (0.0) |
| outcome.several | census | 3/16 (0.1875) | 1/13 (0.0769) |
| outcome.one | census | 9/16 (0.5625) | 7/13 (0.5385) |
| outcome.no-program | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.lines | census | 5/16 (0.3125) | 4/13 (0.3077) |
| answer.several | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.no-row | census | 7/16 (0.4375) | 4/13 (0.3077) |
| answer.inconsistent | census | 3/16 (0.1875) | 1/13 (0.0769) |
| answer.incomplete | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.not-decided | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.flagged | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.invalid | census | 1/16 (0.0625) | 4/13 (0.3077) |
| answer.no-query | census | 0/16 (0.0) | 0/13 (0.0) |
| answer.given | census | 15/16 (0.9375) | 9/13 (0.6923) |
| gold.answers | census | 16 | 13 |
| stand-in.right | stand-in | 4/16 (0.25) | 3/13 (0.2308) |
| stand-in.wrong | stand-in | 11/16 (0.6875) | 6/13 (0.4615) |
| stand-in.no-answer | stand-in | 1/16 (0.0625) | 4/13 (0.3077) |
| record.dirty | census | 0 | 0 |
| record.replayed | census | 1 | 1 |
| record.on-battery | census | 0 | 0 |

Records: `exp-0005` (config `sha256:d17511e3b430da2696096db449e0a8a183ab15764f58973f69b049206ce59599`, commit `d22e24c69dcfc659758f3d570a408af8f3036428`, arm B2, split s2.2.5 `sha256:2947b9e00c917ef69267bfcbce5ca30b64b30c4d55dec241830623e683ea674a`); `exp-0006` (config `sha256:8c56eab16a3547ee267521e7702f2832ea77ac34df8762be6b7fa45ae96f4056`, commit `d22e24c69dcfc659758f3d570a408af8f3036428`, arm B2, split s2.2.5 `sha256:a54f8e9efc4c488f13acc7fc8c0da7bf4140d7e15297e4ce30d299e4149bf55e`). Written by `einaf report` from the records alone.
