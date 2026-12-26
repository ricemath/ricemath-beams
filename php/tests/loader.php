<?php

declare(strict_types=1);

// Given the loader order, the exception names every place that was tried and a good path loads.
require __DIR__ . '/support.php';

use RiceMath\Beams\{BeamsException, ErrorKind, Native};

use function RiceMath\Beams\Tests\{bootstrap, check, root};

bootstrap();
$good = getenv('RICEMATH_BEAMS_LIB');
check(is_string($good) && is_file($good), 'the C library is not built at ' . (string) $good);
try {
    Native::load('/nonexistent/place/lib.so', '/nonexistent/folder');
    check(false, 'a missing library was loaded');
} catch (BeamsException $e) {
    check($e->kind === ErrorKind::LibraryNotFound, 'kind is LibraryNotFound');
    foreach (['RICEMATH_BEAMS_LIB=/nonexistent/place/lib.so', '/nonexistent/folder', 'system search for ' . Native::fileName()] as $place) {
        check(str_contains($e->reason, $place), "the message does not name: $place");
    }
}
check(Native::load($good, '/nonexistent/folder')->rm_beams_version() !== '', 'the environment path loads');
// The folder php/lib/ is the second place: a copy of the library in a temporary folder loads without the variable.
$dir = sys_get_temp_dir() . '/ricemath-beams-php-' . getmypid();
mkdir($dir);
copy($good, $dir . '/' . Native::fileName());
try {
    check(Native::load(null, $dir)->rm_beams_version() !== '', 'the folder path loads');
} finally {
    unlink($dir . '/' . Native::fileName());
    rmdir($dir);
}
// A wrong environment path falls through to the next place.
check(Native::load('/nonexistent/place/lib.so', dirname($good))->rm_beams_version() !== '', 'a wrong environment path falls through to the folder');
check(is_dir(root() . '/php/lib'), 'php/lib exists');
echo "PHP loader: order, fall-through and the message that names what was tried\n";
