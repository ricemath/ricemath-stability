# Language coverage

Each language package of RiceMath Stability has the same functions as the C header. A language can
miss a function when the language cannot hold it. Each such function has a row in the table below
with the technical reason. A function that a language does not have yet is not in this table: the
list `tools/language_gaps.txt` names it, and the list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel-xll | version | every worksheet function of the add-in takes numbers and returns a number (the shapes S1 to S4 of the function list); the version is text, and the add-in has no text result |
