<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The table of the loans.
 */
class LoansTable extends Table
{
    public function initialize(array $config): void
    {
        $this->belongsTo('Books');
    }
}
