<?php

namespace App\Controller;

/**
 * Books Controller
 *
 * @property \App\Model\Table\BooksTable $Books
 */
class BooksController extends AppController
{
    public function index()
    {
        $this->set('books', $this->Books->find());
        $this->set('loans', $this->fetchTable('Loans')->find());
    }
}
