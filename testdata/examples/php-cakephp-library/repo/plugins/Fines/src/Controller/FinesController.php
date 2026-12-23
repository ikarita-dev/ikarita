<?php

namespace Fines\Controller;

use App\Controller\AppController;

/**
 * Shows the fines of a reader.
 */
class FinesController extends AppController
{
    public function index()
    {
        $this->set('late', $this->fetchTable('Loans')->find());
    }
}
