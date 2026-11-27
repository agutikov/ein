%% The description of the function ein_solve, declared to the model in the probe of the tool (einaf::tool_probe):
%% what the function does, then what the steps' prompt holds of Ein, the excerpt of the reference, the catalogue
%% and the examples whole, as the whole program in one call shows them (steps/whole.v1.md); nothing of the
%% contract's steps.
Runs an Ein program through Ein's kernel and returns what the command `ein solve program.ein` prints of it: the answer the program's statements allow, each query's values with its :goal-text, or the parse error or the refusal that stops the program, with where it is. The argument is the whole program, as a file would hold it; a call keeps nothing of an earlier call. What follows is what you need to write Ein: its reference, the catalogue of its standard library, and examples.

{{excerpt}}
{{catalogue}}
# Examples

Each is a text and the program a formalizer wrote for it. Their texts are not yours.

{{examples}}
