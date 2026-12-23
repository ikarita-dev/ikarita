<?php

use App\Kernel;

return static fn (array $context) => new Kernel($context['APP_ENV'], false);
