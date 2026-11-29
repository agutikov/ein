# Region trace

```text
  asked             all of R — describe
  states (k_s)      0
  commitments (k_c) 0
  exhausted         yes — every commitment is classified: this is all of R
  empty             every node is dead — root's own fixpoint holds a contradiction
  lattice           monotone (the static check) — R is convex: no hole
  universe          no candidate: R is {∅} or empty, decided by root alone
  route             the state route, every alive state once — L1 dead is upward-closed · L3 a commitment's state is its closure's · L4 the lines are local
  work              1 saturation · 0 facts beyond root · 1 layer
```

## Root — 8 steps

### Step 1 — `irreflexive`

> (irreflexive loops) violated: self-loop loops(A,A).

Premises: `loops(A, A)`

Derives `false`.

<dot>

### Step 2 — `std.core.inconsistent`

> a state that derives a contradiction is inconsistent

Premises: `false`

States `:ein inconsistent`: the state is inconsistent, and the step derives no fact.

<dot>

### Step 3 — `std.contradiction.clash-of-0`

> std.algebra.bijective is declared.

Premises: `relation(std.algebra.bijective)`

Derives `std.contradiction.clash-0(std.algebra.bijective)`.

<dot>

### Step 4 — `std.contradiction.clash-of-0`

> std.algebra.join is declared.

Premises: `relation(std.algebra.join)`

Derives `std.contradiction.clash-0(std.algebra.join)`.

<dot>

### Step 5 — `std.contradiction.clash-of-0`

> loops is declared.

Premises: `relation(loops)`

Derives `std.contradiction.clash-0(loops)`.

<dot>

### Step 6 — `std.contradiction.clash-of-1`

> std.algebra.bijective is declared with one argument.

Premises: `relation(std.algebra.bijective, R)` — R is bijective: functional, injective, total and surjective

Derives `std.contradiction.clash-1(std.algebra.bijective)`.

<dot>

### Step 7 — `std.contradiction.clash-of-2`

> loops is declared with two arguments.

Premises: `relation(loops, Node, Node)` — Node points at Node

Derives `std.contradiction.clash-2(loops)`.

<dot>

### Step 8 — `std.contradiction.clash-of-3`

> std.algebra.join is declared with three arguments.

Premises: `relation(std.algebra.join, R, S, U)` — U holds wherever R or S holds

Derives `std.contradiction.clash-3(std.algebra.join)`.

<dot>

## N — 1 minimal dead sets

<details>
<summary>∅ — dead</summary>

Core: `(loops A A)`

Refuted by `irreflexive`.

</details>
