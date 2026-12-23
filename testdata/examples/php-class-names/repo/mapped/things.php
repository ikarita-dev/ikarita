<?php

namespace Mapped;

/** A class that only the classmap finds. */
final class Thing
{
    public static function level(): \Acme\Level
    {
        return \Acme\Level::High;
    }
}
