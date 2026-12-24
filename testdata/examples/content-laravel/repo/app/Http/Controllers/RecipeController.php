<?php

namespace App\Http\Controllers;

use App\Support\RecipeBook;

/**
 * Shows the list of the recipes and each recipe.
 */
class RecipeController
{
    public function __construct(private RecipeBook $book)
    {
    }

    public function index()
    {
        return view('recipes.index', ['names' => $this->book->names()]);
    }

    public function show(string $name)
    {
        return view('recipes.show', ['text' => $this->book->text($name)]);
    }
}
