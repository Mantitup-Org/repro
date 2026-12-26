from datetime import date

import pytest

from bookings import prices
from bookings.models import Booking


@pytest.mark.parametrize("room, cents", [("single", 17800), ("double", 25800)])
def test_two_nights(guest, room, cents):
    booking = Booking("B-2", guest, room, date(2026, 5, 4), date(2026, 5, 6))
    assert prices.total(booking) == cents


class TestDiscounts:
    def test_spring_voucher(self, guest):
        booking = Booking("B-3", guest, "single", date(2026, 5, 4), date(2026, 5, 5), "SPRING")
        assert prices.total(booking) == 8010

    def test_a_week_is_cheaper(self, week):
        assert week.nights == 7
        assert prices.total(week) == 56070
