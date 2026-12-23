<?php

namespace Acme;

use Acme\Admin\User as Admin;
use Acme\Model\{Customer, Order};
use Mapped\Thing;

/**
 * Names a class in each way that PHP has.
 */
final class Everything extends Base implements Contract
{
    use Helper;

    public ?Order $order = null;

    public function run(Admin $admin, Customer|Extra $who): Level
    {
        $old = new \Old_Mail_Sender();
        $near = namespace\Near::make();

        return $who instanceof Extra ? Level::High : Thing::level($admin, $old, $near);
    }
}
