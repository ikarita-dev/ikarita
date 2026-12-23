<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * Loans Model
 */
class LoansTable extends Table
{
    public function initialize(array $config): void
    {
        $this->belongsTo('Books');
    }
}
