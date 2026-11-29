%% The questions step 1's thinking answers, a heading each, in the order the thinking answers them: what the
%% text is made of, the parts step 1 writes. Each section says what a line of it is, and what part of the
%% program it decides. Read by einaf::thinking: a line that begins with "## " is a heading; the lines under it,
%% to the next heading, are its instruction. Implements docs/einaf/14-thinking.md § 1 (the questions of step 1).
## Sentences
Which sentences state something, which deny something, and which ask? A line a sentence, in the text's order: `states:`, `denies:` (it says that something does not hold) or `asks:`, then the sentence word for word.
It decides: the statements, each sentence the `:source` of its facts, a denial's a stored negation; the answer query.

## Things
What things does the text name or describe, and which words name the same thing? A line a thing: the name the program will spell it, a colon, and every phrase of the text that names it, each in quotes.
It decides: the names, and which words are one name.

## Kinds
What kinds are there, and which thing is of which? A line a kind: the kind as the program will spell it, a colon, and its things.
It decides: the memberships.

## Relations
Which words relate things, and between how many? A line a relation: its name in the sentence's own voice, a label for each place, a colon, and the text's words in quotes. An active and a passive of one verb are two relations.
It decides: the `relation` forms, a label a place.

## Properties
What is said of one thing alone? A line a property: its name, the label of its one place, a colon, and the text's words in quotes.
It decides: the relations of one place.

## Attributes
What does each thing have exactly one of: a colour, a drink, a count of apples? A line: the kind of thing, a colon, and the kinds of the values it has one of.
It decides: the values' kinds; the one-to-one of step 2.

## Quantities
Which values are numbers, and which operations does the question need? A line a number: the numeral as the program writes it, a colon, and the text's words in quotes; then a line `asks:` and each operation (sum, difference, product, quotient, comparison).
It decides: the numerals; the calculator's requests.

## Changes
Does anything change: a transfer, a moment before and after? A line a moment: its name, a colon, and when it is, by the sentences.
It decides: the moments the statements are at.

## Question
What is asked, which relation answers it, and what is the answer sentence? A line `goal:` and the goal as the query will write it, a variable where each answer stands; a line `answer:` and the sentence, `{?x}` where each value stands.
It decides: the answer query's `:goal` and `:goal-text`.
