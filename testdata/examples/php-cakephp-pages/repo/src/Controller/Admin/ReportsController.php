<?php

namespace App\Controller\Admin;

use App\Controller\AppController;

/**
 * Shows the numbers of the month to the staff.
 */
class ReportsController extends AppController
{
    public function index(): void
    {
        $this->set('loans', $this->fetchTable('Loans')->find());
    }
}
