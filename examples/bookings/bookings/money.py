from decimal import ROUND_HALF_UP, Decimal

RATES = {"EUR": Decimal("1"), "USD": Decimal("1.09"), "GBP": Decimal("0.85")}
SYMBOLS = {"EUR": "€", "USD": "$", "GBP": "£"}


def convert(cents: int, currency: str) -> int:
    amount = Decimal(cents) * RATES[currency]
    return int(amount.quantize(Decimal("1"), rounding=ROUND_HALF_UP))


def show(cents: int, currency: str) -> str:
    return f"{SYMBOLS[currency]}{cents / 100:,.2f}"
