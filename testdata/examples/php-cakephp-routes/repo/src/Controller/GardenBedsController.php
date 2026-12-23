<?php
declare(strict_types=1);

namespace App\Controller;

/**
 * Shows the beds of the garden and who has them.
 */
class GardenBedsController extends AppController
{
    public function beforeFilter(): void
    {
    }

    public function index(): void
    {
    }

    public function viewAll(): void
    {
    }

    public function edit(): void
    {
        $this->viewBuilder()->setTemplate('form');
    }

    public function _count(): void
    {
    }

    protected function check(): void
    {
    }
}
