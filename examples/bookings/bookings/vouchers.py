from .models import Voucher

VOUCHERS = [
    Voucher("SPRING", 10),
    Voucher("WINTER", 20, active=False),
    Voucher("LOYAL-15", 15),
]


def find(code):
    for voucher in VOUCHERS:
        if voucher.code == code and voucher.active:
            return voucher
    return None
