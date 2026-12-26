"""Print the invoices of a small hotel."""

import sys

from bookings import report
from bookings.data import BOOKINGS


def main(arguments):
    currency = arguments[0] if arguments else "EUR"
    print(report.render(BOOKINGS, currency))


if __name__ == "__main__":
    main(sys.argv[1:])
