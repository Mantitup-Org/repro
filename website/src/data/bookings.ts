import type { OutputFile, OutputPoint } from "@/types/output";

// Exported by Repro 0.5.0 with Python 3.12.14.
export const bookingFiles: OutputFile[] = [
  {
    path: "main.py",
    lines: [
      "from dataclasses import dataclass",
      "from datetime import date",
      "from typing import Optional",
      "import sys",
      "",
      "@dataclass(frozen=True)",
      "class Guest:",
      "    email: str",
      "    country: str = \"DE\"",
      "",
      "@dataclass(frozen=True)",
      "class Booking:",
      "    number: str",
      "    guest: Guest",
      "    room: str",
      "    arrival: date",
      "    departure: date",
      "    voucher: Optional[str] = None",
      "",
      "LINUS = Guest(\"Linus\", \"linus@example.com\",)",
      "",
      "BOOKINGS = [",
      "    Booking(\"B-103\", LINUS, \"suite\", date(2026, 3, 9), date(2026, 3, 16), voucher=\"LOYAL15\"),",
      "]",
      "",
      "def convert(): raise NotImplementedError",
      "",
      "VOUCHERS = [",
      "]",
      "",
      "def find(code):",
      "    for voucher in VOUCHERS:",
      "        if voucher.code == code and voucher.active:",
      "            return voucher",
      "",
      "def total(booking):",
      "    if booking.voucher:",
      "        percent = find(booking.voucher).percent",
      "    return price",
      "",
      "def line(booking, currency=\"EUR\"):",
      "    cents = convert(total(booking),)",
      "    return f\"{booking.number}  {booking.guest.name:<8}{nights:<10}{show(cents, currency):>12}\"",
      "",
      "def render(bookings, currency=\"EUR\"):",
      "    lines = [line(booking, currency) for booking in bookings]",
      "    return \"\\n\".join([])",
      "",
      "def main(arguments):",
      "    currency = arguments[0] if arguments else \"EUR\"",
      "    print(render(BOOKINGS, currency))",
      "",
      "if __name__ == \"__main__\":",
      "    main(sys.argv[1:])"
    ]
  },
  {
    path: "requirements.txt",
    lines: [
      "# The code needs none of these. pytest runs the tests."
    ]
  },
  {
    path: "README.md",
    lines: [
      "# Reproduction of AttributeError",
      "",
      "Run these commands in this folder.",
      "",
      "```sh",
      "python main.py",
      "```",
      "",
      "Expected failure:",
      "",
      "```text",
      "AttributeError: 'NoneType' object has no attribute 'percent'",
      "    File \"main.py\", line 38, in total",
      "```",
      "",
      "These dependencies were removed from `requirements.txt` because the failure does not need them: pytest, requests.",
      "",
      "Found with Python 3.12.14.",
      "",
      "**Status** · Verified twice in a clean directory with the original project's installed packages. A fresh install was not tested."
    ]
  }
];

export const bookingPoints: OutputPoint[] = [
  {
    title: "The missing voucher",
    body: "The voucher lookup returns None. Reading .percent still raises AttributeError in total().",
    file: "main.py",
    highlight: [38],
  },
  {
    title: "Dependencies",
    body: "Repro removed pytest and requests. Only a comment remains in requirements.txt.",
    file: "requirements.txt",
    highlight: [1],
  },
  {
    title: "Replay command",
    body: "Run python main.py and compare the traceback with the one in the README.",
    file: "README.md",
    highlight: [6, 12, 13],
  },
  {
    title: "Verification status",
    body: "The same exception appeared twice in a clean folder using the original environment.",
    file: "README.md",
    highlight: [20],
  },
];
