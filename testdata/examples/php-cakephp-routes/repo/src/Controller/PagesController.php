<?php
declare(strict_types=1);

namespace App\Controller;

class PagesController extends AppController
{
    public function display(string ...$path): void
    {
        $this->render(implode('/', $path));
    }
}
