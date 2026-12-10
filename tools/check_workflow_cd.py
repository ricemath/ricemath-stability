#!/usr/bin/env python3
# Standard-library check: a before-script-linux value of a workflow must not change the directory
# with cd outside a subshell ( ... ), because the next command of the action runs in that directory.
# Usage: check_workflow_cd.py --self-test | check_workflow_cd.py <folder-or-file>...
import os
import re
import sys

KEY = re.compile(r'^(\s*)(?:-\s*)?before-script-linux:\s*(.*)$')
CD = re.compile(r'cd(?=\s|$)')


def value_text(lines, index):
    """Return the joined text of the value that starts on lines[index] (block or inline)."""
    key_indent = len(KEY.match(lines[index]).group(1))
    inline = KEY.match(lines[index]).group(2).strip()
    parts = [] if inline in ('', '>', '>-', '|', '|-') else [inline]
    for line in lines[index + 1:]:
        if line.strip() == '':
            continue
        if len(line) - len(line.lstrip()) <= key_indent:
            break
        parts.append(line.strip())
    return ' '.join(parts)


def unsafe_cd(text):
    """True when a cd command is found at parenthesis depth 0 (outside a subshell)."""
    depth = 0
    for position, char in enumerate(text):
        if char == '(':
            depth += 1
        elif char == ')':
            depth = max(0, depth - 1)
        elif depth == 0 and (position == 0 or text[position - 1] in ' \t&;|') and CD.match(text, position):
            return True
    return False


def scan(text):
    """Return (line_number, value) pairs that change the directory outside a subshell."""
    lines = text.split('\n')
    found = []
    for index, line in enumerate(lines):
        if KEY.match(line):
            value = value_text(lines, index)
            if unsafe_cd(value):
                found.append((index + 1, value))
    return found


def self_test():
    cases = [
        ('( cd .. && make )', False),
        ('cd .. && make', True),
        ('make && cd sub', True),
        ('(cd a) && cd b', True),
        ('( cd .. && cargo build && cp x y )', False),
        ('echo abcd', False),
        ('make; cd x', True),
        ('abc cd', True),
        ('cdx && make', False),
    ]
    for text, expected in cases:
        if unsafe_cd(text) != expected:
            print('check_workflow_cd: self-test failed for: ' + text, file=sys.stderr)
            return 1
    print('check_workflow_cd: self-test ok')
    return 0


def main(args):
    if args == ['--self-test']:
        return self_test()
    files = []
    for arg in args:
        if os.path.isdir(arg):
            files += [os.path.join(arg, n) for n in sorted(os.listdir(arg)) if n.endswith('.yml')]
        else:
            files.append(arg)
    status = 0
    for path in files:
        with open(path, encoding='utf-8') as handle:
            for line_number, value in scan(handle.read()):
                print('check_workflow_cd: ERROR: %s:%d: cd outside a subshell in before-script-linux: %s'
                      % (path, line_number, value), file=sys.stderr)
                status = 1
    if status == 0:
        print('check_workflow_cd: ok')
    return status


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
