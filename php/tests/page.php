<?php

declare(strict_types=1);

// Given php/README.md and the other pages, the PHP page is complete and no page calls PHP "under construction".
require __DIR__ . '/support.php';

use function RiceMath\Beams\Tests\{bootstrap, check, root};

bootstrap();
$page = (string) file_get_contents(root() . '/php/README.md');
$last = -1;
foreach (['## What it does', '## Install', '## Complete example', '## How to read an error',
    '## How to read a result with a standard deviation', '## PHP functions', '## Function guide', '## Release notes'] as $heading) {
    $at = strpos($page, $heading);
    check($at !== false && $at > $last, "heading missing or out of order: $heading");
    $last = $at;
}
check(str_contains($page, 'ffi.enable') && str_contains($page, 'preload'), 'the page must explain ffi.enable and preloading');
check(str_contains($page, 'composer.json') && str_contains($page, '"type": "path"'), 'the page must show a Composer path repository');
check(str_contains($page, '](https://github.com/ricemath/ricemath-beams/tree/main/php)'), 'the page must link the source folder');
check(str_ends_with(rtrim($page), '<!-- user-page -->'), 'the last line must be the user-page marker');
foreach (['Maven Central', 'Packagist', 'NuGet', 'package index'] as $word) {
    $text = preg_replace('/The package is not on any package index\./', '', $page);
    check(!str_contains((string) $text, $word), "the page must not name $word");
}
foreach (['php/README.md', 'README.md', 'docs/pages/functions.md', 'java/README.md', 'docs/pages/under-construction.md'] as $file) {
    $text = (string) file_get_contents(root() . '/' . $file);
    check(!str_contains($text, 'PHP (under construction)'), "$file calls PHP under construction");
    check($file === 'php/README.md' || str_contains($text, '[PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md)'), "$file lacks the PHP link");
}
$uc = (string) file_get_contents(root() . '/docs/pages/under-construction.md');
check(!str_contains($uc, '## PHP') && !str_contains($uc, 'id="php"'), 'under-construction.md still has a PHP section');
preg_match_all('/^\| `/m', $page, $m);
check(count($m[0]) >= 20, 'the function table has too few lines');
check(preg_match('/```php\n.*?\n```.*?```text\n.+?\n```/s', $page) === 1, 'the page needs a php block and a text block');
echo "PHP page: sections, links and example blocks are complete\n";
