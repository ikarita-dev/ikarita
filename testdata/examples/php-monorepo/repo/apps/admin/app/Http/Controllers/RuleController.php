<?php

namespace App\Http\Controllers;

use Acme\Tax\Rule;

/**
 * Shows a tax rule to the office.
 */
class RuleController
{
    public function show(Rule $rule): Rule
    {
        return $rule;
    }
}
