<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Stability\ErrorKind;
use RiceMath\Stability\Measured;
use RiceMath\Stability\Stability;
use RiceMath\Stability\StabilityException;

try {
    Stability::eulerLoad(200000.0, 1e6, 0.0);
    check(false, 'error not raised');
} catch (StabilityException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind');
    check($error->position === 2 && $error->field === 'l_eff', 'position and field');
    check($error->reason === 'must be finite and greater than 0', 'reason');
    check(str_contains($error->getMessage(), 'InvalidInput'), 'message');
    check($error->set === 0 && $error->expected === 0 && $error->found === 0, 'detail fields');
}
check(Stability::eulerLoad(1.0, 1.0, 1.0) > 0, 'call after an error');
check(Stability::errorKind(769) === ErrorKind::InvalidInput, 'decode kind');
check(Stability::errorKindName(769) === 'invalid_input', 'decode name');
check(Stability::version() !== '', 'version');

try {
    Stability::eulerLoadF32(NAN, 1.0, 1.0);
    check(false, 'NaN not rejected');
} catch (StabilityException $error) {
    check($error->kind === ErrorKind::NotFinite || $error->kind === ErrorKind::InvalidInput, 'NaN kind');
}

try {
    Stability::eulerLoadU(new Measured(1.0, -1.0), Measured::exact(1.0), Measured::exact(1.0));
    check(false, 'negative standard deviation not rejected');
} catch (StabilityException $error) {
    check($error->field === 'std_dev', 'std_dev field');
}

try {
    Stability::eulerLoadPropagate([1.0], [0.0]);
    check(false, 'wrong count not rejected');
} catch (StabilityException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'count kind');
}

$near = Stability::eulerLoadU(new Measured(200000.0, 200000.0), Measured::exact(8.0), Measured::exact(4.0));
check($near->note !== 0 && $near->noteText() !== null, 'near-limit note');
echo "errors: passed\n";
