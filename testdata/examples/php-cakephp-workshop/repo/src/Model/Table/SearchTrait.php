<?php

namespace App\Model\Table;

use Cake\ORM\Query\SelectQuery;

trait SearchTrait
{
    public function searchFor(string $text): SelectQuery
    {
        return $this->find()->where(['name LIKE' => "%$text%"]);
    }
}
