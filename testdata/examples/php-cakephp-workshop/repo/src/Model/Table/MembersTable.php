<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The people who own a bike.
 */
class MembersTable extends Table
{
    use SearchTrait;
}
