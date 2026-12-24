"""Uses the newest words of Python."""

lazy from parts import clean


class Box[T = int]:
    pass


try:
    clean
except ValueError, TypeError:
    pass

match clean:
    case {"a": 1, **rest}:
        name = t"{rest}"
