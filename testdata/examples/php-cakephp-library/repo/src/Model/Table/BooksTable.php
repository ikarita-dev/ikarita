<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The books of the library, with their authors and their loans.
 */
class BooksTable extends Table
{
    public function initialize(array $config): void
    {
        $this->belongsTo('Authors');
        $this->hasMany('OpenLoans', ['className' => 'Loans']);
        $this->hasMany('Fines', ['className' => 'Fines.Fines']);
    }
}
