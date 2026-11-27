# Q-M2.70 — How is a record released, now that none is committed?

**Status:** open

**Raised 2026-11-27 by [S2.5.1](../../s2.5.1_experiment_record.md)**, re-aiming its plan to
[the user's rule on what is committed](../../../README.md#what-is-committed).

**The question.** The milestone's Level D asks for *the records released* ([README § Acceptance](../../../README.md#acceptance),
item 10), and the research plan's Stage Q for *raw results, not just charts*. The stage's plan had the records
committed, a file over 10 MiB kept beside them as a release asset. By the rule of 2026-11-26 a run's record is
something a script writes again with no agent, so it is not committed: it lives under its experiment's `out/`, which
git ignores, on the host that ran it. A record made with the model is written again only with the model and the GPU,
and a run with a sampler that draws is not written again the same. What releases the records the milestone's tables
and its claim cite?

| | what | what it costs |
|---|---|---|
| **A** (the default) | at the Level D gate ([P2.10](../../../p2.10_result_artifact_demo/README.md)), each cited record's `out/` packed whole, one archive an experiment, named by its id and its `config.json`'s digest, published beside the repository (a release asset); until then kept on the host | nothing until the gate; a host lost before it loses its records |
| B | the same archives made at each level's gate, each kept off the repository where the user says | a place to keep them |
| C | the records a table cites committed, on the user's word for those records, as the rule allows (*except if I explicitly ask for*) | 3 to 4 MB a record of the one shot today, 73 % of it the calls whole ([S2.5.1 § Record](../../s2.5.1_experiment_record.md#record)) |

**The default that stands**: A. Nothing of it is built now; the record's layout needs no change for any of the
three, since a record is one folder that names everything it read by path and digest.
