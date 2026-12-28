<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/** Run a PHP snippet in a new process with the given library variable; return its output. */
function runSnippet(string $code, ?string $lib): string
{
    $env = ['PATH' => (string) getenv('PATH')];
    if ($lib !== null) {
        $env['RICEMATH_STABILITY_LIB'] = $lib;
    }
    $boot = var_export(__DIR__ . '/bootstrap.php', true);
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', "require $boot; $code"];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    proc_close($process);

    return $out;
}

$snippet = 'try { RiceMath\Stability\Stability::version(); echo "loaded"; }'
    . ' catch (RiceMath\Stability\StabilityException $e) { echo $e->getMessage(); }';

$bad = '/no/such/dir/libricemath_stability_capi.so';
$out = runSnippet($snippet, $bad);
check(str_contains($out, 'LibraryNotFound'), 'kind LibraryNotFound: ' . $out);
check(str_contains($out, $bad), 'message names the variable path');
check(str_contains($out, 'lib' . DIRECTORY_SEPARATOR), 'message names the lib folder');
check(str_contains($out, 'libricemath_stability_capi'), 'message names the system name');

$good = (string) getenv('RICEMATH_STABILITY_LIB');
check($good !== '' && is_file($good), 'the gate sets RICEMATH_STABILITY_LIB to the built library');
check(runSnippet($snippet, $good) === 'loaded', 'the variable loads the library');
echo "loader: passed\n";
