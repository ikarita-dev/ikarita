"""
parcel.client
~~~~~~~~~~~~~

Asks the post for the state of a parcel.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._fast import weigh
from ._version import version
from .errors import LostError

if TYPE_CHECKING:
    from ._models import Parcel


class Client:
    def send(self, parcel: Parcel) -> None: ...


class AsyncClient: ...
