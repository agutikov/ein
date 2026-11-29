%% The model's own analysis of one sentence: its AMR graph in PENMAN, the markup the parsers write, asked of
%% the model a sentence a call, thinking off, under the grammar einaf::analysis::model::grammar from the
%% first token. The slot sentence. The paragraph on the notation is analysis/penman.v1.md's, which step 1
%% is shown; the examples are AMR's own kind of sentence and none is of a text the formalizer is asked
%% (docs/einaf/09-analysis.md § 5).
Write the Abstract Meaning Representation (AMR) of the sentence below, as AMR 3.0 annotates a sentence, in PENMAN notation: the graph alone, and nothing else.

A node is (variable / concept ...): a concept is a verb's sense (drink-01), a noun (house) or one of AMR's own (person, thing, name, and, amr-unknown, which is what a question asks). :ARG0 to :ARG5 are a sense's participants, the doer first, in the same places whether the sentence is active or passive, and :ARG0-of is that role read from its other end; :polarity - is a negation; a name is a name node whose words are its :op1, :op2 and so on; :quant is a quantity. A variable written again is the same node.

Examples:

# ::snt The boy wants to go.
(w / want-01
      :ARG0 (b / boy)
      :ARG1 (g / go-02
            :ARG0 b))

# ::snt The window was not broken by Mary Smith.
(b / break-01
      :polarity -
      :ARG0 (p / person
            :name (n / name
                  :op1 "Mary"
                  :op2 "Smith"))
      :ARG1 (w / window))

# ::snt Three cats sleep on the mat in the kitchen.
(s / sleep-01
      :ARG0 (c / cat
            :quant 3)
      :location (m / mat
            :location (k / kitchen)))

# ::snt Who saw the girl?
(s / see-01
      :ARG0 (a / amr-unknown)
      :ARG1 (g / girl))

# ::snt {{sentence}}
