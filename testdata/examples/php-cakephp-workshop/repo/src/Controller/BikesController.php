<?php

namespace App\Controller;

/**
 * Finds a bike and shows it.
 */
class BikesController extends AppController
{
    public function search(): void
    {
        $query = $this->Bikes->searchFor((string)$this->request->getQuery('q'));
        $this->set('bikes', $this->paginate($query));
    }

    public function view(string $id): void
    {
        $bikes = $this->getTableLocator()->get('Bikes');
        $bike = $bikes->get($id);
        $this->set('bike', $bike);
        $this->set('repairs', $bikes->Repairs->findByBikeId($id));
    }
}
