<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(__DIR__ . '/../README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $text) {
    check(!str_contains($page, $text . ' ') || str_contains($page, 'not on ' . $text), "page claims $text");
}
check(preg_match('/^## Release notes$/m', $page) === 1, 'no release notes');

// Each C function has a line in the table of the page: its camelCase name in backticks.
$names = headerFunctions();
check($names !== [], 'no function name found in the C headers');
$missing = [];
foreach ($names as $name) {
    $base = preg_replace('/(_f32)?(_u|_propagate(_f32)?)?$/', '', substr($name, strlen('rm_stability_')));
    $camel = lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $base))));
    if (in_array($base, ['error_kind', 'error_kind_name', 'version', 'note'], true) || str_starts_with($base, 'note_')) {
        continue;
    }
    if (!str_contains($page, "| `$camel` |")) {
        $missing[$camel] = true;
    }
}
check($missing === [], 'no table line on the page for: ' . implode(', ', array_keys($missing)));

// Run the example of the page and compare its output with the output of the page.
check(preg_match('/## Example.*?```php\n(.*?)```.*?Output:\n\n```text\n(.*?)```/s', $page, $m) === 1, 'no example');
$dir = repoRoot() . '/target/php/example';
if (!is_dir($dir . '/vendor')) {
    mkdir($dir . '/vendor', 0777, true);
}
$src = var_export(realpath(__DIR__ . '/../src'), true);
file_put_contents($dir . '/vendor/autoload.php', "<?php\nspl_autoload_register(static function (string \$class): void {\n"
    . "    \$p = 'RiceMath\\\\Stability\\\\';\n    if (str_starts_with(\$class, \$p)) {\n"
    . "        require $src . '/' . substr(\$class, strlen(\$p)) . '.php';\n    }\n});\n");
file_put_contents($dir . '/example.php', $m[1]);
$command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $dir . '/example.php'];
$process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
$out = (string) stream_get_contents($pipes[1]);
$err = (string) stream_get_contents($pipes[2]);
check(proc_close($process) === 0 && $err === '', "the example failed: $err");
check($out === $m[2], "the example output differs from the page:\n$out");
echo "page: passed, example ran and agreed\n";
