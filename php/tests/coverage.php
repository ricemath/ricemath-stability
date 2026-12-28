<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/** Return the lines of the not-in-this-package table as name => reason. */
function excluded(string $path): array
{
    $found = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
        if ($line[0] !== '#' && substr_count($line, "\t") === 1) {
            [$name, $reason] = explode("\t", $line);
            $found[$name] = $reason;
        }
    }

    return $found;
}

/** Return the names that have no call in the wrapper source and no line in the table. */
function missing(array $names, string $source, array $excluded): array
{
    return array_values(array_filter(
        $names,
        static fn (string $n): bool => !isset($excluded[$n]) && !preg_match('/\b' . preg_quote($n, '/') . '\b/', $source),
    ));
}

$names = headerFunctions();
check($names !== [], 'no function name found in the C headers');
$source = '';
foreach (glob(__DIR__ . '/../src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$table = excluded(__DIR__ . '/../not-in-this-package.tsv');
$lost = missing($names, $source, $table);
check($lost === [], 'no wrapper call and no table line for: ' . implode(', ', $lost));
// The check must fail, and name the function, when a function has neither.
check(missing(['rm_stability_no_such_function'], $source, []) === ['rm_stability_no_such_function'], 'self-check');
foreach (array_keys($table) as $name) {
    check(in_array($name, $names, true), "the table names $name, which is not in the headers");
}
echo 'coverage: passed, ' . count($names) . ' C functions, ' . count($table) . " not in this package\n";
