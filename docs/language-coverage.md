# Language coverage

Each language package of RiceMath Stability has the same functions as the C header. A language can
miss a function when the language cannot hold it. Each such function has a row in the table below
with the technical reason. A function that a language does not have yet is not in this table: the
list `tools/language_gaps.txt` names it, and the list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| excel-xll | version | every worksheet function of the add-in takes numbers and returns a number (the shapes S1 to S4 of the function list); the version is text, and the add-in has no text result |
| ada | `*_ratio` | the forms of this language come with its own task |
| ada | `*_i64` | the forms of this language come with its own task |
| cobol | `*_ratio` | the forms of this language come with its own task |
| cobol | `*_i64` | the forms of this language come with its own task |
| csharp | `*_ratio` | the forms of this language come with its own task |
| csharp | `*_i64` | the forms of this language come with its own task |
| excel | `*_ratio` | the forms of this language come with its own task |
| excel | `*_i64` | the forms of this language come with its own task |
| excel-xll | `*_ratio` | the forms of this language come with its own task |
| excel-xll | `*_i64` | the forms of this language come with its own task |
| fortran | `*_ratio` | the forms of this language come with its own task |
| fortran | `*_i64` | the forms of this language come with its own task |
| go | `*_ratio` | the forms of this language come with its own task |
| go | `*_i64` | the forms of this language come with its own task |
| java | `*_ratio` | the forms of this language come with its own task |
| java | `*_i64` | the forms of this language come with its own task |
| matlab | `*_ratio` | the forms of this language come with its own task |
| matlab | `*_i64` | the forms of this language come with its own task |
| perl | `*_ratio` | the forms of this language come with its own task |
| perl | `*_i64` | the forms of this language come with its own task |
| python | `*_ratio` | the forms of this language come with its own task |
| python | `*_i64` | the forms of this language come with its own task |
| r | `*_ratio` | the forms of this language come with its own task |
| r | `*_i64` | the forms of this language come with its own task |
| wasm | `*_i64` | JavaScript uses the same `Ratio` method for bigint integers and ratios; a separate integer method would duplicate that signature |
