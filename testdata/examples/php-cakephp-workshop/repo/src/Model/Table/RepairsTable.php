<?php

namespace App\Model\Table;

use Cake\ORM\Query\SelectQuery;
use Cake\ORM\Table;

/**
 * The repairs, open and closed.
 */
class RepairsTable extends Table
{
    public function initialize(array $config): void
    {
        $this->addAssociations([
            'belongsTo' => ['Bikes'],
            'hasMany' => ['Parts'],
        ]);
    }

    public function findOpen(SelectQuery $query): SelectQuery
    {
        return $query->innerJoinWith('Bikes')->where(['closed' => false]);
    }

    public function afterSave($event, $repair): void
    {
        $this->Bikes->updateAll(['seen' => date('c')], ['id' => $repair->bike_id]);
    }

    public function afterDelete($event, $repair): void
    {
        $this->Parts->deleteAll(['repair_id' => $repair->id]);
    }
}
