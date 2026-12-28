<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Stability\Stability;
use RiceMath\Stability\StabilityException;

const TOLERANCE = 1e-9;
$replayed = [];

function camelName(string $snake): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $snake))));
}

function number(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** @return list<float> */
function numbers(string $text): array
{
    return array_map('number', explode(',', $text));
}

function near(float $got, float $want, string $what): void
{
    check(abs($got - $want) <= TOLERANCE * max(abs($want), 1e-300) + 1e-300, "$what: got $got, want $want");
}

/** Replay the plain tables in double or in float; return the row count. */
function replayPlain(bool $single): int
{
    $root = repoRoot() . '/tests';
    $files = [$root . '/fixtures/' . ($single ? 'cases_f32.tsv' : 'cases.tsv')];
    $extra = glob($root . '/data/*.tsv') ?: [];
    sort($extra);
    foreach ($extra as $file) {
        $name = basename($file);
        if ($name !== 'uncertain_reference.tsv' && str_ends_with($name, '_f32.tsv') === $single) {
            $files[] = $file;
        }
    }
    $eps = $single ? 1.1920928955078125e-7 : 2.220446049250313e-16;
    $count = 0;
    foreach ($files as $file) {
        foreach (file($file, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
            if ($line[0] === '#' || str_starts_with($line, 'function')) {
                continue;
            }
            replayRow(explode("\t", $line), $single, $eps);
            ++$count;
        }
    }

    return $count;
}

/** @param list<string> $c */
function replayRow(array $c, bool $single, float $eps): void
{
    $GLOBALS['replayed'][$c[0]] = true;
    $method = camelName($c[0]) . ($single ? 'F32' : '');
    try {
        $result = Stability::$method(...numbers($c[3]));
        check($c[5] === '-', 'expected an error: ' . implode(' ', $c));
        $value = is_float($result) ? $result : array_values(get_object_vars($result))[(int) $c[4]];
        $want = (float) $c[6];
        $tolerance = (float) $c[8] * $eps * (float) $c[7];
        check(abs($value - $want) <= $tolerance, 'oracle mismatch: ' . implode(' ', $c) . " got $value");
        if ($c[9] !== '-') {
            $cross = (float) $c[9];
            check(abs($value - $cross) <= $tolerance + abs($cross - $want), 'cross mismatch: ' . implode(' ', $c));
        }
    } catch (StabilityException $error) {
        $expected = $c[5];
        check($expected !== '-', 'unexpected error: ' . implode(' ', $c) . ' ' . $error->getMessage());
        if (str_starts_with($expected, 'InvalidInput:')) {
            check($error->kind->name === 'InvalidInput', implode(' ', $c));
            check($error->field === substr($expected, 13), implode(' ', $c));
        } elseif ($expected === 'NotConverged') {
            check($error->kind->name === 'NotConverged' && $error->set === 2, implode(' ', $c));
        } else {
            check($error->kind->name === 'NotFinite', implode(' ', $c));
        }
    }
}

/** Replay the identity rows of the uncertain table; return the row count. */
function replayUncertain(): int
{
    $rows = 0;
    $lines = file(repoRoot() . '/tests/data/uncertain_reference.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);
    foreach ($lines ?: [] as $line) {
        $f = explode("\t", $line);
        if ($line[0] === '#' || $f[0] === 'function' || $f[3] !== 'identity') {
            continue;
        }
        $GLOBALS['replayed'][$f[0]] = true;
        $name = camelName($f[0]);
        $values = numbers($f[1]);
        $devs = numbers($f[2]);
        $plain = Stability::$name(...$values);
        $first = is_float($plain) ? $plain : array_values(get_object_vars($plain))[0];
        $result = Stability::{$name . 'Propagate'}($values, $devs, null, true);
        // The value must keep the bits of the plain call.
        check(pack('e', $result->values[0]) === pack('e', $first), "$name value");
        near($result->stdDevs[0], (float) $f[5], "$name stdDev");
        foreach (numbers($f[4]) as $i => $want) {
            near((float) $result->gradient[$i], $want, "$name gradient $i");
        }
        $measured = array_map(static fn (float $v, float $d) => new RiceMath\Stability\Measured($v, $d), $values, $devs);
        $u = Stability::{$name . 'U'}(...$measured);
        $u0 = is_object($u) && property_exists($u, 'value') ? $u : array_values(get_object_vars($u))[0];
        check(pack('e', $u0->value) === pack('e', $first), "$name measured value");
        near($u0->stdDev, (float) $f[5], "$name measured stdDev");
        ++$rows;
    }

    return $rows;
}

$double = replayPlain(false);
$single = replayPlain(true);
$rows = replayUncertain();
check($double > 600 && $single > 100 && $rows > 0, 'empty replay');
echo "replay: passed, $double double rows, $single float rows, $rows uncertain rows\n";
$bases = [];
foreach (headerFunctions() as $name) {
    $base = preg_replace('/(_f32)?(_u|_propagate(_f32)?)?$/', '', substr($name, strlen('rm_stability_')));
    if (!in_array($base, ['error_kind', 'error_kind_name', 'version', 'note', 'note_text'], true)) {
        $bases[$base] = true;
    }
}
foreach (array_keys($bases) as $base) {
    if (!isset($GLOBALS['replayed'][$base])) {
        echo "replay: no replay data for $base (the data tables have no row for it; not a failure)\n";
    }
}
