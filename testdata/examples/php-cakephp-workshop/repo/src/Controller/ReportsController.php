<?php

namespace App\Controller;

/**
 * Counts the work of a month.
 */
class ReportsController extends AppController
{
    protected ?string $defaultTable = 'Repairs';

    public function month(): void
    {
        $join = [
            'Bills' => ['table' => 'bills', 'type' => 'LEFT', 'conditions' => ['Bills.repair_id = Repairs.id']],
        ];
        if ($this->request->getQuery('dealer')) {
            $join['Dealers'] = ['table' => 'bike_dealers', 'conditions' => ['Dealers.id = Repairs.dealer_id']];
        }
        $this->set('rows', $this->Repairs->find()->select(['Repairs.id'])->join($join));
    }

    public function parts(): void
    {
        $contain = ['Bikes' => ['Owners']];
        $contain[] = 'Bikes.Labels';
        $prices = $this->fetchTable('Prices')->find()->where(['current' => true]);
        $this->set('rows', $this->Repairs->find()
            ->contain($contain)
            ->innerJoin(['Shelves' => 'part_shelves'], ['Shelves.repair_id = Repairs.id'])
            ->leftJoin(['Prices' => $prices], ['Prices.shelf_id = Shelves.id']));
    }

    public function compare(string $table): void
    {
        $this->set('rows', $this->Repairs->find()
            ->join(['Other' => ['table' => $table, 'conditions' => ['Other.id = Repairs.id']]]));
    }
}
