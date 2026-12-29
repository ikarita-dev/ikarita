<?php

namespace App\Controller;

/**
 * Shows the songs that the choir knows.
 */
class SongsController extends AppController
{
    public function index(): void
    {
        $this->set('songs', $this->Songs->find()->all());
    }
}
