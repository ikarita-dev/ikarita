<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The parts that a repair used.
 */
class PartsTable extends Table
{
    public function initialize(array $config): void
    {
        $this->setTable('spare_parts');
    }
}
