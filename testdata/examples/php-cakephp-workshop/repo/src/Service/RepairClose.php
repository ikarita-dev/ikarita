<?php

namespace App\Service;

use Cake\ORM\Locator\LocatorAwareTrait;

/**
 * Closes a repair and writes its bill.
 */
class RepairClose
{
    use LocatorAwareTrait;

    public function run(object $repair): void
    {
        $repair->closed = true;
        $repairs = $this->fetchTable('Repairs');
        $repairs->getConnection()->transactional(function () use ($repairs, $repair): void {
            $repairs->saveOrFail($repair);
            $this->bill($repair);
        });
    }

    private function bill(object $repair): void
    {
        $bills = $this->fetchTable('Bills');
        $bills->save($bills->newEntity(['repair_id' => $repair->id]));
    }
}
