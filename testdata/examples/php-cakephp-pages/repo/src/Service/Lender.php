<?php

namespace App\Service;

use Cake\ORM\TableRegistry;

/**
 * Lends one book to one member and writes the loan.
 */
class Lender
{
    public function lend(object $book, int $days): void
    {
        $loans = TableRegistry::getTableLocator()->get('Loans');
        $loans->save($loans->newEntity(['book_id' => $book->id, 'days' => $days]));
    }
}
