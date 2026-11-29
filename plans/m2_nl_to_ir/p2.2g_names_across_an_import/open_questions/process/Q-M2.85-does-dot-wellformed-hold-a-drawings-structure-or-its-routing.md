# Q-M2.85 — Does `dot_wellformed` hold a drawing's structure, or its routing?

**Status:** ruled by the user, 2026-11-29; [S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md) makes it true
**Raised 2026-11-29 by [S2.2g.4](../../s2.2g.4_selecting_words_without_labels.md)**, from the gate's one failure on its
commit ([§ 13](../../s2.2g.4_selecting_words_without_labels.md#13-the-gates-failure-one-view-graphvizs-spline-router-does-not-route))

## The question

`ein-render/tests/dot_wellformed.rs` put every corpus view to `dot -Tsvg` and failed it on any line Graphviz wrote to
stderr. After S2.2g.4, `examples/zebra3.3.ein`'s knowledge base as loaded, folded, is one view of 6 728 on which this
host's Graphviz (16.1.1) writes `lib/pathplan/shortest.c:338: triangulation failed` and `…:205: cannot find triangle
path`: its spline router finds no shortest path for one edge's curve, draws that edge by its fallback, exits 0 and
drops nothing. No attribute tried clears it, and taking out any one of 141 of the view's 292 edges does. Is such a
warning a refusal of the DOT, or a routing the test does not judge?

## The options

- **Hold the structure, not the routing**: a view fails on a non-zero exit, on an error, on a warning no list names,
  and where the laid-out output lacks a node or an edge of the DOT; the router's fallback passes where the output is
  whole. The user's rule that a test verifies a drawing's structure and not its layout, applied to routing.
- **A change of the KB view's writer** that routes every corpus view on this host and on the runner's build, verified
  by `utils/ci_container.sh`.
- **Leave it**: the gate red on this host by one view.

## The ruling, 2026-11-29

**The user**: *"Check structure, not routing"*, on the option put to them as *"dot_wellformed fails on a real
Graphviz error, or on output missing a node or edge of the DOT. A spline-router fallback warning whose output still
holds every node and edge passes. This follows your rule that tests check structure, not layout. AGENTS.md's Graphviz
paragraph is updated to match."*

**Read as**, and made true by S2.2g.4:

- **A view fails** where `dot` exits non-zero or writes an error; where it writes a warning the test's list
  (`ROUTER_FALLBACK`) does not name; and where its laid-out output, read off `dot -Tjson`, lacks a node or an edge of
  the DOT, or holds one the DOT does not state. The DOT's nodes and edges are read off its text by DOT's grammar, by
  the test itself, and each node and edge of the output must have a position.
- **The list names the spline router's fallback alone**, `lib/pathplan/shortest.c`'s *triangulation failed* and
  *cannot find triangle path*: each changes how one edge is curved. A new kind of warning refuses the view until it is
  listed, with what it says; none passes in silence.
- **`ranksep=0.55` stays** (`dot_util::POLYGON_RANKSEP`): it is why the overlay and Levi digraphs lay out with no
  warning on the runner's x86-64-v3 build.
- **The sweep names** every view it passed on the router's fallback, with `-- --nocapture`.

A question of the process: it stays in `plans/`, and AGENTS.md's paragraphs on Graphviz say it.
