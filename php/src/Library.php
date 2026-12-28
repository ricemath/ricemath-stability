<?php

declare(strict_types=1);

namespace RiceMath\Stability;

use FFI;
use FFI\CData;

/** Load the C library and run the calls for the generated methods. */
final class Library
{
    private static ?FFI $ffi = null;

    /** Return the FFI object. Order: RICEMATH_STABILITY_LIB, php/lib/, system search. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new StabilityException(ErrorKind::LibraryNotFound, '', 'the PHP extension ffi is not loaded');
        }
        $header = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                self::$ffi = FFI::cdef($header, $path);

                return self::$ffi;
            } catch (FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new StabilityException(
            ErrorKind::LibraryNotFound,
            '',
            'the C library was not found; tried: ' . implode('; ', $tried),
        );
    }

    /** @return list<string> */
    private static function candidates(): array
    {
        $file = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_stability_capi.dylib',
            'Windows' => 'ricemath_stability_capi.dll',
            default => 'libricemath_stability_capi.so',
        };
        $list = [];
        $env = getenv('RICEMATH_STABILITY_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $file;
        $list[] = $file;

        return $list;
    }

    /** Throw when a status code is not 0. */
    public static function check(int $status, CData $detail): void
    {
        if ($status !== 0) {
            throw StabilityException::fromDetail($status, $detail);
        }
    }

    /**
     * Run a plain call with the given inputs and number of outputs.
     *
     * @param list<float> $inputs
     * @return list<float>
     */
    public static function call(string $name, string $type, array $inputs, int $outputs): array
    {
        $ffi = self::ffi();
        $outs = [];
        $args = $inputs;
        for ($i = 0; $i < $outputs; ++$i) {
            $outs[] = $ffi->new($type);
            $args[] = FFI::addr($outs[$i]);
        }
        $detail = $ffi->new('rm_stability_error_detail');
        $args[] = FFI::addr($detail);
        self::check($ffi->$name(...$args), $detail);

        return array_map(static fn (CData $cell): float => $cell->cdata, $outs);
    }

    /**
     * Run a call with measured inputs.
     *
     * @param list<Measured> $inputs
     * @return list<MeasuredResult>
     */
    public static function callMeasured(string $name, string $type, array $inputs, int $outputs): array
    {
        $ffi = self::ffi();
        $suffix = $type === 'float' ? '_f32' : '';
        $args = [];
        foreach ($inputs as $input) {
            $cell = $ffi->new('rm_measured' . $suffix);
            $cell->value = $input->value;
            $cell->std_dev = $input->stdDev;
            $args[] = $cell;
        }
        $outs = [];
        for ($i = 0; $i < $outputs; ++$i) {
            $outs[] = $ffi->new('rm_measured_out' . $suffix);
            $args[] = FFI::addr($outs[$i]);
        }
        $detail = $ffi->new('rm_stability_error_detail');
        $args[] = FFI::addr($detail);
        self::check($ffi->$name(...$args), $detail);

        return array_map(
            static fn (CData $cell): MeasuredResult => new MeasuredResult($cell->value, $cell->std_dev, $cell->note),
            $outs,
        );
    }

    /**
     * Run a propagate call.
     *
     * @param array{0: list<float>, 1: list<float>, 2: list<list<float>>|list<float>|null, 3: bool} $args
     */
    public static function propagate(string $name, string $type, array $args, int $inputs, int $outputs): PropagateResult
    {
        [$values, $stdDevs, $corr, $gradient] = $args;
        if (count($values) !== $inputs || count($stdDevs) !== $inputs) {
            throw new StabilityException(
                ErrorKind::InvalidInput,
                'values',
                'expected ' . $inputs . ' values and ' . $inputs . ' standard deviations',
            );
        }
        $ffi = self::ffi();
        $in = $ffi->new($type . '[' . $inputs . ']');
        $dev = $ffi->new($type . '[' . $inputs . ']');
        for ($i = 0; $i < $inputs; ++$i) {
            $in[$i] = $values[$i];
            $dev[$i] = $stdDevs[$i];
        }
        $matrix = null;
        if ($corr !== null) {
            $flat = array_merge(...array_map(static fn ($row): array => (array) $row, $corr));
            $matrix = $ffi->new($type . '[' . ($inputs * $inputs) . ']');
            foreach (array_values($flat) as $i => $number) {
                $matrix[$i] = $number;
            }
        }
        $outValue = $ffi->new($type . '[' . $outputs . ']');
        $outDev = $ffi->new($type . '[' . $outputs . ']');
        $outNote = $ffi->new('int32_t[' . $outputs . ']');
        $grad = $gradient ? $ffi->new($type . '[' . ($inputs * $outputs) . ']') : null;
        $detail = $ffi->new('rm_stability_error_detail');
        self::check(
            $ffi->$name($in, $dev, $matrix, $outValue, $outDev, $outNote, $grad, FFI::addr($detail)),
            $detail,
        );

        return new PropagateResult(
            self::list($outValue, $outputs),
            self::list($outDev, $outputs),
            self::list($outNote, $outputs),
            $grad === null ? null : self::list($grad, $inputs * $outputs),
        );
    }

    /** @return list<float|int> */
    private static function list(CData $array, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; ++$i) {
            $out[] = $array[$i];
        }

        return $out;
    }
}
