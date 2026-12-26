import logging

from . import vouchers
from .models import Booking

log = logging.getLogger(__name__)

ROOMS = {"single": 8900, "double": 12900, "suite": 24900}
WEEKLY_DISCOUNT = 10


def base_price(booking: Booking) -> int:
    price = ROOMS[booking.room] * booking.nights
    # A week or longer is cheaper.
    if booking.nights > 7:
        price -= price * WEEKLY_DISCOUNT // 100
    return price


def total(booking: Booking) -> int:
    price = base_price(booking)
    if booking.voucher:
        percent = vouchers.find(booking.voucher).percent
        price -= price * percent // 100
    log.debug("%s costs %s", booking.number, price)
    return price
