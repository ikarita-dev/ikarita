<?php

use Migrations\BaseMigration;

class CreateChoir extends BaseMigration
{
    public function change(): void
    {
        $this->table('songs', ['comment' => 'The songs that the choir can sing'])
            ->addColumn('title', 'string')
            ->create();

        $this->table('concerts')
            ->addColumn('day', 'date')
            ->create();
    }
}
