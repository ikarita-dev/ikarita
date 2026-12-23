<?php
declare(strict_types=1);

namespace App\Controller\Admin\Logs;

use App\Controller\AppController;

class EntriesController extends AppController
{
    public function view(int $id): void
    {
        $this->render('/Admin/Dashboard/index');
    }
}
