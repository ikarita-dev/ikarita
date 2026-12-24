<?php

namespace App\Controller;

use App\Service\Lender;
use Cake\Core\Configure;

/**
 * Shows the books and lends them.
 */
class BooksController extends AppController
{
    private Lender $lender;

    public function initialize(): void
    {
        parent::initialize();
        $this->lender = new Lender();
    }

    public function index(): void
    {
        $this->set('books', $this->Books->find());
    }

    public function view(string $id): void
    {
        $this->set('book', $this->book($id));
        $this->set('loans', $this->fetchTable('Loans')->find());
    }

    public function lend(string $id): void
    {
        $this->lender->lend($this->book($id), Configure::read('Loans.days'));
        $this->render('view');
    }

    public function label(string $id): void
    {
        $this->viewBuilder()->disableAutoLayout();
        $this->set('book', $this->book($id));
    }

    private function book(string $id): object
    {
        return $this->Books->get($id);
    }
}
