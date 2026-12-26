from datetime import date

from .models import Booking, Guest

ADA = Guest("Ada", "ada@example.com", country="GB")
GRACE = Guest("Grace", "grace@example.com", country="US")
LINUS = Guest("Linus", "linus@example.com", country="FI")

BOOKINGS = [
    Booking("B-101", ADA, "single", date(2026, 3, 2), date(2026, 3, 5), voucher="SPRING"),
    Booking("B-102", GRACE, "double", date(2026, 3, 6), date(2026, 3, 8)),
    Booking("B-103", LINUS, "suite", date(2026, 3, 9), date(2026, 3, 16), voucher="LOYAL15"),
]
