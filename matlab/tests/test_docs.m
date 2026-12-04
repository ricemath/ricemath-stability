function test_docs(document)
    % TEST_DOCS Compare the documented script, output and generated API inventory.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n([^`]+)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing MATLAB example block');
    assert(strcmp(block{1}, fileread(script)), 'Documented script differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s*```text\n([^`]+)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    actual = evalc('eval(fileread(script))');
    expected = strsplit(block{1}, '\n');
    actual = strsplit(actual, '\n');
    assert(numel(actual), numel(expected), 'Example output line count differs');
    for line = 1:numel(expected)
        assert(strcmp(actual{line}, expected{line}), ...
               sprintf('Example output line %d: expected "%s", got "%s"', ...
                       line, expected{line}, actual{line}));
    end
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = [strsplit(strtrim(listing), '\n'), {'version'}];
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.stability.' names{index} '('])), ...
               ['Undocumented function: ' names{index}]);
    end
end

%!test
%! % Given the document, running the example checks its source, output and API names.
%! test_docs();

%!test
%! % Given an altered output line, the comparison reports the exact line that differs.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, sprintf('\neuler_load: '), sprintf('\neuler_load: changed '));
%! fail('test_docs(document)', 'Example output line 1:');

%!test
%! % Given a removed output line, the comparison names the first displaced line.
%! document = fileread('docs/matlab.md');
%! document = regexprep(document, '(?m)^k_sway: [^\n]+\n', '');
%! fail('test_docs(document)', 'Example output line 4:');

%!test
%! % Given an extra output line, the comparison names the unexpected line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, sprintf('```text\n'), sprintf('```text\nextra\n'));
%! fail('test_docs(document)', 'Example output line 1:');

%!test
%! % Given an appended output line, the comparison names the line beyond actual output.
%! document = fileread('docs/matlab.md');
%! document = regexprep(document, '(?m)^(error: status=[^\n]+)\n```', '$1\nextra\n```');
%! fail('test_docs(document)', 'Example output line 7:');

%!test
%! % Given changed example source, the comparison reports script drift.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, '% EXAMPLE Elastic mechanics', '% EXAMPLE Changed mechanics');
%! fail('test_docs(document)', 'Documented script differs from example.m');

%!test
%! % Given an omitted API entry, the inventory comparison identifies the function.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, 'ricemath.stability.torsional_load(', 'missing.torsional_load(');
%! fail('test_docs(document)', 'Undocumented function: torsional_load');
