<?php

namespace App\Model\Table;

use Cake\ORM\Table;

/**
 * The bikes that the workshop knows.
 */
class BikesTable extends Table
{
    use SearchTrait;

    public function initialize(array $config): void
    {
        $this->belongsTo('Owners', ['className' => 'Members']);
        $this->hasMany('Repairs');
        $this->belongsToMany('Labels');
    }
}
