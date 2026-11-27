# Q-M2.61 — Does the tool's argument stay free of a grammar?

**Status:** open
**Raised:** by [S2.2c.3](../../s2.2c.3_the_tool_probed.md), 2026-11-27, on its nine episodes
**Owner:** the user; [S2.4.6](../../../p2.4_loop/s2.4.6_ein_as_a_tool.md)

**The question.** In the tool as ruled ([Q-M2.13](../../../open_questions/einaf/Q-M2.13-who-calls-the-kernel.md)),
*nothing holds the syntax: the model writes Ein as it can, and a parse error is what the tool returns*; the user's
words were that writing Ein *may be not impossible without GBNF*. The probe measured it: the model called at once in
every episode and none of its 72 programs printed an answer in eight calls; 44 were refused at the parse, and a refusal
came back the same in 18 of the 38 that were followed by another call
([L-M2.87](../../findings/model/L-M2.87-with-nothing-holding-the-syntax-no-episode-s-eight-programs-reach-one-that-prints-an-answer.md)).
The model's native call carries the program between `<parameter=program>` and `</parameter>`, where a grammar could
begin lazily at a token and hold the argument to Ein's whole grammar (`root`, [the grammars](../../../../../docs/einaf/06-grammars.md))
while the model still decides whether to call and what to write. Does the tool's argument stay free, or may a grammar
hold it?

**The default that stands**: free, as ruled; the tool waits for [S2.4.6](../../../p2.4_loop/s2.4.6_ein_as_a_tool.md)
as planned, after the filter.

**The alternatives.**

1. **Free** (the default): the probe's arrangement, and what the user ruled; a grammar on the filter only.
2. **The argument held by Ein's whole grammar**, from the parameter's opening to its closing tag: a parse error can no
   longer be the reply, a load's refusal and the read-out still are, and the decision to call stays the model's.
3. **The argument held by a step's grammar** (the program's own vocabulary, [the grammars § 3](../../../../../docs/einaf/06-grammars.md#3-a-grammar-a-step)):
   narrower, and nearer the filter, from which it then differs by who decides to call.

**What bears on it.** The 14 programs that loaded answered nothing either
([E-152](../../evaluation/answer/E-152-every-program-the-model-got-to-load-was-answered-one-with-no-row-and-nothing-said-why.md)):
a grammar removes the parse refusals and not the missing theory. And the model left its own reasoning the moment it
was offered the function ([L-M2.86](../../findings/model/L-M2.86-offered-ein-solve-the-model-calls-it-in-its-first-turn-and-stops-reasoning-the-puzzle-out.md)),
which no grammar changes.
