# L-M2.52 — P2.2's records of step 2 on no longer replay by digest, and a slim call's request only its own commit renders

**Status:** open
**Found:** by [S2.2c.1](../../p2.2c_decoding_and_model_alone/s2.2c.1_a_generation_that_ends.md), 2026-11-27, setting out to make P2.2's looped calls
again
**Owner:** none in the phase; it bears on [S2.5.1](../../p2.5_harness/s2.5.1_experiment_record.md), the record

## What

**Today's EinAf renders no request of P2.2's step 2 or later as P2.2 made it.** The prompt of step 2 shows the
catalogue, whose text began with the library's digest until S2.2e.5 took it out
([L-M2.31](../../p2.2e_kernel_fixes/findings/einaf/L-M2.31-einafs-recorded-model-runs-carry-the-librarys-digest.md));
so `einaf steps run --replay` on S2.2.4's records and `einaf from-text --replay` on S2.2.5's answer step 1 and then
`not-recorded` (S2.2.4's `youngest`, S2.2.5's `module-dir/bystander`, tried). The records are as they were; what
reads them moved.

**What the stage did instead.** A call P2.2 recorded whole is made again from its own request (`einaf generate
--under`), and a run is judged on today's code by reading its record **in order**, whatever the requests
(`--replay-in-order`, `einaf::model::replay::InOrder`): S2.2.4's `youngest` so read gives its recorded steps, their
writers of H and their stops. **A call recorded slim keeps no request**: the four calls only S2.2.5 made were
rendered again by S2.2.5's own code, a checkout of `8c2037b0` whose one shot was patched to write its calls whole
(`again/requests.sh`, `again/patch_s225.py`), each request held to the slim record's digest.

## What it costs

A record replays by digest only while the code that renders its prompts does not move; past that, a whole record
still gives its requests and a slim one gives only their digests. A slim record is a tenth of a whole one
(S2.2.5's § 3); what it cannot give back is the request.
