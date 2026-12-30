<?php

declare(strict_types=1);

// Given each function of the C headers, the package has a PHP method or a row in docs/language-coverage.md.
require __DIR__ . '/support.php';

use RiceMath\Beams\Beams;

use function RiceMath\Beams\Tests\{bootstrap, camel, check, fail, headerFunctions, root};

bootstrap();
$functions = headerFunctions();
check(count($functions) > 40, 'header parser found ' . count($functions) . ' functions; zero or too few is a failure');

$reasons = [];
foreach (explode("\n", (string) file_get_contents(root() . '/docs/language-coverage.md')) as $line) {
    $cells = array_map('trim', explode('|', $line));
    if (count($cells) >= 5 && $cells[1] === 'PHP' && str_starts_with($cells[2], 'rm_beams_') && $cells[3] !== '') {
        $reasons[$cells[2]] = $cells[3];
    }
}
$page = (string) file_get_contents(root() . '/php/README.md');
$calls = 0;
$documented = 0;
foreach ($functions as $function) {
    $name = substr($function, strlen('rm_beams_'));
    $single = (bool) preg_match('/_f32(_u|_propagate)?$/', $name);
    $method = camel(preg_replace('/_f32/', '', $name)) . ($single ? 'F32' : '');
    if (method_exists(Beams::class, $method)) {
        check(str_contains($page, $method . '('), "method $method is missing from php/README.md");
        $calls++;
    } elseif (isset($reasons[$function])) {
        $documented++;
    } else {
        fail("$function has no PHP method $method and no row for PHP in docs/language-coverage.md");
    }
}
foreach (array_keys($reasons) as $function) {
    check(in_array($function, $functions, true), "docs/language-coverage.md names $function, which is not in the headers");
}
echo 'PHP header coverage: ' . count($functions) . " functions, $calls with a method, $documented with a named reason\n";
