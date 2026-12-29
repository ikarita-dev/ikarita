<?php

namespace App\Controller;

/**
 * Shows a concert, and cancels it.
 */
class ConcertsController extends AppController
{
    public function view(string $id): void
    {
        $this->set('concert', $this->Concerts->get($id));
        $this->set('songs', $this->fetchTable('Songs')->find()->all());
    }

    public function cancel(string $id): void
    {
        $this->Concerts->delete($this->Concerts->get($id));
    }
}
