from dataclasses import dataclass
from datetime import date
from typing import Optional


@dataclass(frozen=True)
class Guest:
    name: str
    email: str
    country: str = "DE"


@dataclass(frozen=True)
class Booking:
    number: str
    guest: Guest
    room: str
    arrival: date
    departure: date
    voucher: Optional[str] = None

    @property
    def nights(self) -> int:
        return (self.departure - self.arrival).days


@dataclass(frozen=True)
class Voucher:
    code: str
    percent: int
    active: bool = True
