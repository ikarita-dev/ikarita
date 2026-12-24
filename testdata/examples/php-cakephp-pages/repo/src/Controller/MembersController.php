<?php

namespace App\Controller;

/**
 * Shows the members of the reading room.
 */
class MembersController extends AppController
{
    public function index(): void
    {
        $this->set('members', $this->Members->find());
    }

    public function view(string $id): void
    {
        $this->set('member', $this->Members->get($id));
        $this->set('loans', $this->fetchTable('Loans')->find());
    }
}
