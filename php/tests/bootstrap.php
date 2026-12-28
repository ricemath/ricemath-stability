<?php

declare(strict_types=1);

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $message at $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Stability\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Return the names of the C functions in the headers; empty when none is found. */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_stability.h', 'ricemath_stability_uncertain.h'] as $file) {
        $text = (string) file_get_contents(repoRoot() . '/capi/include/' . $file);
        $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('/\b(rm_stability_\w+)\s*\(/', $text, $found);
        array_push($names, ...$found[1]);
    }

    return array_values(array_unique($names));
}
