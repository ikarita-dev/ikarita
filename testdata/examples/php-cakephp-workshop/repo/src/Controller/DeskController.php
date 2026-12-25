<?php

namespace App\Controller;

/**
 * Shows the work of today.
 */
class DeskController extends AppController
{
    protected ?string $defaultTable = 'Repairs';

    public function index(): void
    {
        $this->set('open', $this->Repairs->find('open')->count());
    }

    public function export(string $table): void
    {
        $this->set('rows', $this->fetchTable($table)->find());
    }

    public function help(): void
    {
    }
}
