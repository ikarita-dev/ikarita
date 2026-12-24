<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The table of the books.
 */
class BooksTable extends Table
{
    public function initialize(array $config): void
    {
        $this->hasMany('Loans');
    }
}
