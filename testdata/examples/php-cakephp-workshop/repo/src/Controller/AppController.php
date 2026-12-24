<?php

namespace App\Controller;

use Cake\Controller\Controller;

class AppController extends Controller
{
    public function beforeFilter($event): void
    {
        $this->fetchTable('Members')->find()->first();
    }

    protected function one(string $id): object
    {
        return $this->fetchTable()->get($id);
    }
}
