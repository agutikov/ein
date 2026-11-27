# S2.2.5's one shot under the metrics

| metric | layer | exp-0005 | exp-0006 |
|---|---|---:|---:|
| episodes | census | 16 | 13 |
| instances | census | 16 | 13 |
| gold.answers | census | 16 | 13 |
| programs.complete | census | 16/16 (1.0) | 13/13 (1.0) |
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
| record.dirty | census | 0 | 0 |
| record.replayed | census | 1 | 1 |
| record.on-battery | census | 0 | 0 |
| h1.accuracy | h1 | 4/16 (macro 0.2821) | 3/13 (macro 0.2308) |
| h1.wrong | h1 | 11/16 (macro 0.6795) | 6/13 (macro 0.4615) |
| h1.no-answer | h1 | 1/16 (macro 0.0385) | 4/13 (macro 0.3077) |
| h1.accuracy.incomplete-unsatisfiable | h1 | 4/16 (macro 0.2821) | 3/13 (macro 0.2308) |
| h1.exact-match | h1 | 4/6 (macro 0.625) | 2/4 (macro 0.5) |
| h1.containment | h1 | 4/6 (macro 0.625) | 2/4 (macro 0.5) |
| h1.accuracy.one | h1 | 0/10 (macro 0.0) | 1/9 (macro 0.1111) |
| h1.ambiguity.precision | h1 | 3/7 (macro 0.4286) | 2/4 (macro 0.5) |
| h1.ambiguity.recall | h1 | 3/4 (macro 0.5) | 2/3 (macro 0.6667) |
| h1.contradiction.precision | h1 | 1/3 (macro 0.3333) | 0/1 (macro 0.0) |
| h1.contradiction.recall | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.right-for-its-reason | h1 | n/a | n/a |
| h1.claim.held | h1 | n/a | n/a |
| h1.claim.refuted | h1 | n/a | n/a |
| h1.claim.not-comparable | h1 | n/a | n/a |
| h1.claim.not-decided | h1 | n/a | n/a |
| h1.claim-rule.held-right | h1 | n/a | n/a |
| h1.claim-rule.held-wrong | h1 | n/a | n/a |
| h1.claim-rule.refuted-right | h1 | n/a | n/a |
| h1.claim-rule.refuted-wrong | h1 | n/a | n/a |
| h1.outcome.one.invalid | h1 | 1/10 (macro 0.0556) | 3/9 (macro 0.3333) |
| h1.outcome.one.flagged | h1 | 0/10 (macro 0.0) | 0/9 (macro 0.0) |
| h1.outcome.one.not-decided | h1 | 0/10 (macro 0.0) | 0/9 (macro 0.0) |
| h1.outcome.one.inconsistent | h1 | 1/10 (macro 0.5) | 1/9 (macro 0.1111) |
| h1.outcome.one.incomplete | h1 | 0/10 (macro 0.0) | 0/9 (macro 0.0) |
| h1.outcome.one.several | h1 | 2/10 (macro 0.1111) | 0/9 (macro 0.0) |
| h1.outcome.one.one | h1 | 6/10 (macro 0.3333) | 5/9 (macro 0.5556) |
| h1.outcome.one.no-program | h1 | 0/10 (macro 0.0) | 0/9 (macro 0.0) |
| h1.outcome.ambiguous.invalid | h1 | 0/4 (macro 0.0) | 1/3 (macro 0.3333) |
| h1.outcome.ambiguous.flagged | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.outcome.ambiguous.not-decided | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.outcome.ambiguous.inconsistent | h1 | 1/4 (macro 0.5) | 0/3 (macro 0.0) |
| h1.outcome.ambiguous.incomplete | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.outcome.ambiguous.several | h1 | 1/4 (macro 0.1667) | 1/3 (macro 0.3333) |
| h1.outcome.ambiguous.one | h1 | 2/4 (macro 0.3333) | 1/3 (macro 0.3333) |
| h1.outcome.ambiguous.no-program | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.outcome.unsatisfiable.invalid | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.flagged | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.not-decided | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.inconsistent | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.incomplete | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.several | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.outcome.unsatisfiable.one | h1 | 1/2 (macro 0.5) | 1/1 (macro 1.0) |
| h1.outcome.unsatisfiable.no-program | h1 | 0/2 (macro 0.0) | 0/1 (macro 0.0) |
| h1.single.ambiguity.precision | h1 | 1/3 (macro 0.3333) | 1/1 (macro 1.0) |
| h1.single.ambiguity.recall | h1 | 1/4 (macro 0.1667) | 1/3 (macro 0.3333) |
| h1.single.contradiction.precision | h1 | 1/3 (macro 0.3333) | 0/1 (macro 0.0) |
| h1.single.contradiction.recall | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.single.differs | h1 | 4/16 (macro 0.1538) | 3/13 (macro 0.2308) |
| h1.maximal.ambiguity.precision | h1 | n/a | n/a |
| h1.maximal.ambiguity.recall | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.maximal.contradiction.precision | h1 | 1/3 (macro 0.3333) | 0/1 (macro 0.0) |
| h1.maximal.contradiction.recall | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.maximal.differs | h1 | 7/16 (macro 0.2692) | 4/13 (macro 0.3077) |
| h1.described.ambiguity.precision | h1 | n/a | n/a |
| h1.described.ambiguity.recall | h1 | 0/4 (macro 0.0) | 0/3 (macro 0.0) |
| h1.described.contradiction.precision | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.described.contradiction.recall | h1 | 1/2 (macro 0.5) | 0/1 (macro 0.0) |
| h1.described.differs | h1 | 8/16 (macro 0.4359) | 4/13 (macro 0.3077) |
| h2.parse | h2 | 16/16 (macro 1.0) | 13/13 (macro 1.0) |
| h2.load | h2 | 15/16 (macro 0.9615) | 9/13 (macro 0.6923) |
| h2.acceptance | h2 | 15/16 (macro 0.9615) | 9/13 (macro 0.6923) |
| outcome.invalid | h2 | 1/16 (macro 0.0385) | 4/13 (macro 0.3077) |
| outcome.flagged | h2 | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| outcome.not-decided | h2 | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| outcome.inconsistent | h2 | 3/16 (macro 0.5) | 1/13 (macro 0.0769) |
| outcome.incomplete | h2 | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| outcome.several | h2 | 3/16 (macro 0.1154) | 1/13 (macro 0.0769) |
| outcome.one | h2 | 9/16 (macro 0.3462) | 7/13 (macro 0.5385) |
| outcome.no-program | h2 | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| calls | h4 | 49 | 39 |
| calls.failed | h4 | 0/49 (0.0) | 0/39 (0.0) |
| tokens.prompt | h4 | 481082 | 451024 |
| tokens.generated | h4 | 75908 | 44791 |
| tokens.thinking | h4 | 0 | 0 |
| stop.end-of-turn | h4 | 44/49 (0.898) | 36/39 (0.9231) |
| stop.max-tokens | h4 | 5/49 (0.102) | 3/39 (0.0769) |
| stop.context-full | h4 | 0/49 (0.0) | 0/39 (0.0) |
| stop.loop | h4 | 0/49 (0.0) | 0/39 (0.0) |
| wall.model | h4 | n/a | n/a |
| wall.kernel.load | h4 | 0.8709 s | 0.7606 s |
| wall.kernel.ask | h4 | 126.9254 s | 0.166 s |
| kernel.questions | h4 | 62 | 51 |
| kernel.faults | h4 | 0 | 0 |
| kernel.saturations | h4 | 58 | 40 |
| kernel.facts | h4 | 3 | 1 |
| kernel.layers | h4 | 0 | 0 |
| kernel.replay.questions | h4 | 94 | 77 |
| kernel.replay.load | h4 | 2.7807 s | 2.2863 s |
| kernel.replay.ask | h4 | 270.0252 s | 60.3763 s |
| kernel.replay.peak-kib | h4 | 1042008 | 7425600 |
| cost.tokens-per-right | h4 | 75908/4 (18977.0) | 44791/3 (14930.3333) |
| cost.calls-per-right | h4 | 49/4 (12.25) | 39/3 (13.0) |
| cost.saturations-per-right | h4 | 58/4 (14.5) | 40/3 (13.3333) |
| certified.single | certified | 9/16 (macro 0.3462) | 7/13 (macro 0.5385) |
| certified.single.not-decided | certified | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| certified.single.p-correct | certified | 2/9 (macro 0.2222) | 2/7 (macro 0.2857) |
| certified.single.p-faithful | certified | n/a | n/a |
| certified.maximal | certified | 11/16 (macro 0.4231) | 8/13 (macro 0.6154) |
| certified.maximal.not-decided | certified | 1/16 (macro 0.0385) | 0/13 (macro 0.0) |
| certified.maximal.p-correct | certified | 3/11 (macro 0.2727) | 3/8 (macro 0.375) |
| certified.maximal.p-faithful | certified | n/a | n/a |
| certified.described | certified | 9/16 (macro 0.3462) | 7/13 (macro 0.5385) |
| certified.described.not-decided | certified | 4/16 (macro 0.2821) | 1/13 (macro 0.0769) |
| certified.described.p-correct | certified | 2/9 (macro 0.2222) | 2/7 (macro 0.2857) |
| certified.described.p-faithful | certified | n/a | n/a |
| certified.flagged | certified | 0/16 (macro 0.0) | 0/13 (macro 0.0) |
| certified.disagree | certified | 0 | 0 |
| stand-in.right | stand-in | 4/16 (0.25) | 3/13 (0.2308) |
| stand-in.wrong | stand-in | 11/16 (0.6875) | 6/13 (0.4615) |
| stand-in.no-answer | stand-in | 1/16 (0.0625) | 4/13 (0.3077) |
| stand-in.agrees | stand-in | 16/16 (1.0) | 13/13 (1.0) |

Records: `exp-0005` (config `sha256:6eee59e889fb1c420bf8f0f148d26ce900f941b5c1ebaa77a4260997a4cdffae`, commit `5ea08820c3221b6c385989331c3de734689dab2a`, arm B2, split s2.2.5 `sha256:2947b9e00c917ef69267bfcbce5ca30b64b30c4d55dec241830623e683ea674a`); `exp-0006` (config `sha256:1211e393da3e1192a8e20359ade1bab9ad508c441140623aa6a5f5a28134998a`, commit `5ea08820c3221b6c385989331c3de734689dab2a`, arm B2, split s2.2.5 `sha256:a54f8e9efc4c488f13acc7fc8c0da7bf4140d7e15297e4ce30d299e4149bf55e`). Written by `einaf report` from the records alone.

## exp-0005: each episode

| episode | family | class | --single | answer | the rule says | stated/1 | stand-in | single | maximal | described | certified | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| zebra/1 | zebra | one | inconsistent | The statements contradict each other. | unsatisfiable | wrong | wrong | unsatisfiable | unsatisfiable | not-decided | none | not-taken |
| zebra-minus-15/1 | zebra | ambiguous | inconsistent | The statements contradict each other. | unsatisfiable | wrong | wrong | unsatisfiable | unsatisfiable | unsatisfiable | none | not-taken |
| zebra-contradiction/1 | zebra | unsatisfiable | inconsistent | The statements contradict each other. | unsatisfiable | right | right | unsatisfiable | unsatisfiable | unsatisfiable | none | not-taken |
| bob1/1 | word | one | one | Bob has 1 apples. / Bob has 3 apples. / Bob has 5 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| gap/1 | word | ambiguous | one | The statements do not determine the answer. | ambiguous | right | right | one | one | one | single, maximal, described | not-taken |
| gap_fact/1 | word | one | one | The statements do not determine the answer. | ambiguous | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| contra/1 | word | unsatisfiable | one | Bob has 5 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| unused/1 | word | one | one | Bob has 1 apples. / Bob has 3 apples. / Bob has 5 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| bystander/1 | word | one | one | Carol has 1 apples. / Carol has 3 apples. / Carol has 5 apples. / Carol has 7 apples. / Carol has 9 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| before/1 | word | one | one | Bob had 1 apples before. / Bob had 3 apples before. / Bob had 5 apples before. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| kinds/1 | word | ambiguous | one | The statements do not determine the answer. | ambiguous | right | right | one | one | one | single, maximal, described | not-taken |
| kinds_full/1 | word | one | one | The statements do not determine the answer. | ambiguous | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| more/1 | word | one | invalid | No answer: the program was refused. | — | no-answer | no-answer | invalid | invalid | invalid | none | not-taken |
| boxes12/1 | word | one | several | The statements do not determine the answer. | ambiguous | wrong | wrong | ambiguous | one | not-decided | maximal | not-taken |
| boxes13/1 | word | ambiguous | several | The statements do not determine the answer. | ambiguous | right | right | ambiguous | one | not-decided | maximal | not-taken |
| pencils/1 | word | one | several | The statements do not determine the answer. | ambiguous | wrong | wrong | ambiguous | not-decided | not-decided | none | not-taken |

## exp-0006: each episode

| episode | family | class | --single | answer | the rule says | stated/1 | stand-in | single | maximal | described | certified | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bob1/1 | word | one | one | Bob has 1 apples. / Bob has 3 apples. / Bob has 5 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| gap/1 | word | ambiguous | one | The statements do not determine the answer. | ambiguous | right | right | one | one | one | single, maximal, described | not-taken |
| gap_fact/1 | word | one | invalid | No answer: the program was refused. | — | no-answer | no-answer | invalid | invalid | invalid | none | not-taken |
| contra/1 | word | unsatisfiable | one | Bob has 5 apples. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| unused/1 | word | one | inconsistent | The statements contradict each other. | unsatisfiable | wrong | wrong | unsatisfiable | unsatisfiable | unsatisfiable | none | not-taken |
| bystander/1 | word | one | one | Carol has 9 apples. | one | right | right | one | one | one | single, maximal, described | not-taken |
| before/1 | word | one | one | Bob had 1 apples before. / Bob had 3 apples before. / Bob had 5 apples before. | one | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| kinds/1 | word | ambiguous | invalid | No answer: the program was refused. | — | no-answer | no-answer | invalid | invalid | invalid | none | not-taken |
| kinds_full/1 | word | one | one | The statements do not determine the answer. | ambiguous | wrong | wrong | one | one | one | single, maximal, described | not-taken |
| more/1 | word | one | invalid | No answer: the program was refused. | — | no-answer | no-answer | invalid | invalid | invalid | none | not-taken |
| boxes12/1 | word | one | invalid | No answer: the program was refused. | — | no-answer | no-answer | invalid | invalid | invalid | none | not-taken |
| boxes13/1 | word | ambiguous | several | The statements do not determine the answer. | ambiguous | right | right | ambiguous | one | not-decided | maximal | not-taken |
| pencils/1 | word | one | one | The statements do not determine the answer. | ambiguous | wrong | wrong | one | one | one | single, maximal, described | not-taken |
