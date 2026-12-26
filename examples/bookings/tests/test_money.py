from bookings import money


def test_converts_and_rounds():
    assert money.convert(1050, "GBP") == 893


def test_shows_the_symbol():
    assert money.show(123456, "USD") == "$1,234.56"
