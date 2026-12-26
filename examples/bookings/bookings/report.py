from . import money, prices


def line(booking, currency="EUR"):
    cents = money.convert(prices.total(booking), currency)
    nights = f"{booking.nights} night{'s' if booking.nights != 1 else ''}"
    return f"{booking.number}  {booking.guest.name:<8}{nights:<10}{money.show(cents, currency):>12}"


def render(bookings, currency="EUR"):
    heading = f"Invoices in {currency}"
    lines = [line(booking, currency) for booking in bookings]
    return "\n".join([heading, "-" * len(heading), *lines])
