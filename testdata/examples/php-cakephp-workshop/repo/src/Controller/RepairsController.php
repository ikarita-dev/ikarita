<?php

namespace App\Controller;

use App\Service\RepairClose;

/**
 * Takes a bike in, and gives it back.
 */
class RepairsController extends AppController
{
    public function index(): void
    {
        $this->set('repairs', $this->paginate());
    }

    public function view(string $id): void
    {
        $repair = $this->Repairs->get($id, contain: ['Bikes' => ['Owners'], 'Parts']);
        $this->set('repair', $repair);
    }

    public function add(): void
    {
        $repair = $this->Repairs->newEntity($this->request->getData(), [
            'associated' => ['Parts'],
        ]);
        $this->Repairs->save($repair);
    }

    public function close(string $id): void
    {
        $close = new RepairClose();
        $close->run($this->one($id));
        $this->render('view');
    }

    public function delete(string $id): void
    {
        $this->Repairs->delete($this->Repairs->get($id));
    }
}
