from datetime import date

import pytest

from bookings.models import Booking, Guest


@pytest.fixture
def guest():
    return Guest("Ada", "ada@example.com")


@pytest.fixture
def week(guest):
    return Booking("B-1", guest, "single", date(2026, 5, 4), date(2026, 5, 11))
