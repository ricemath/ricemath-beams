<?php

declare(strict_types=1);

// Given an input that the library rejects, the PHP error has the kind and the fields and the process goes on.
require __DIR__ . '/support.php';

use RiceMath\Beams\{Beam, Beams, BeamsException, ErrorKind};

use function RiceMath\Beams\Tests\{bootstrap, check};

bootstrap();
try {
    Beams::influenceReactionA(4.0, -1.0);
    check(false, 'load_x below 0 was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput, got ' . $e->kind->name);
    check($e->field === 'load_x', 'field is load_x, got ' . $e->field);
    check($e->reason !== '', 'reason is empty');
    check(($e->detailCode & 255) === 1, 'detail code carries kind 1');
    check(str_contains($e->getMessage(), 'InvalidInput') && str_contains($e->getMessage(), 'load_x'), 'message names kind and field');
}
try {
    Beams::at(new Beam(0, 4.0, 2.0, 10.0), 1.0, -5.0, 1.0);
    check(false, 'a negative e was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'e', 'negative e gives InvalidInput on e');
}
try {
    Beams::reactions(new Beam(99, 4.0));
    check(false, 'beam kind 99 was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'kind', 'unknown kind gives InvalidInput on kind');
}
try {
    Beams::at(new Beam(0, 4.0, 2.0, 10.0), NAN, 1.0, 1.0);
    check(false, 'NaN x was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'NaN x gives InvalidInput');
}
try {
    Beams::reactionsPropagate(0, [4.0], [0.1]);
    check(false, 'a short input list was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::LengthMismatch, 'short list gives LengthMismatch');
}
try {
    Beams::influenceReactionAPropagate([4.0, 2.0], [-0.1, 0.0]);
    check(false, 'a negative std_dev was accepted');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->field === 'std_dev', 'negative std_dev names std_dev');
}
try {
    Beams::continuousSpanEnds([]);
    check(false, 'zero spans were accepted');
} catch (BeamsException $e) {
    check($e->kind !== ErrorKind::Panic, 'zero spans give an error, not a panic');
}
check(Beams::influenceReactionA(4.0, 1.0) === 0.75, 'a good call after the errors still works');
echo "PHP errors: kind, field and reason are set, and the process goes on\n";
