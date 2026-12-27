# /// script
# requires-python = ">=3.11"
# ///
"""Recompute the expected answers of CASE-STAG-001 (stagville-currency.md).

Single-file script without dependencies. Amounts are read from the page image
of page 75 of the Stagville blotter. All arithmetic is exact and in shillings,
so rounding happens only in the final comparison with the document's figures.
The script checks the arithmetic of the contract. It is not an implementation
of the operations and does not establish that a reading is historically right.

Usage: python research-artefacts/cases/check_stagville_currency.py
"""

from fractions import Fraction as F

CENT = F(1, 100)
PENNY = F(1, 12)


def lsd(pounds: int, shillings: int = 0, pence: F | int = 0) -> F:
    """Return a pounds, shillings and pence amount in shillings."""
    return F(pounds) * 20 + shillings + F(pence) / 12


def expect(label: str, actual: F, stated: F | str, tolerance: F = CENT / 2) -> None:
    if abs(actual - F(stated)) > tolerance:
        raise SystemExit(
            f"{label}: computed {float(actual):.4f}, stated {float(F(stated)):.4f}"
        )


# Entry: (amount in the description, amount in the account columns)
BILLS = {
    "S1": (lsd(67, 14, F(21, 2)), lsd(112, 18, 1)),
    "S2": (lsd(61, 0, 6), lsd(101, 14, 2)),
    "S3": (lsd(59, 9, 2), lsd(99, 2)),
    "S4": (lsd(4, 10), lsd(7, 10)),
}
RECORDED_TOTAL = lsd(321, 4, 3)
TOBACCO, TOBACCO_COLUMNS, TOBACCO_CORRECTED = lsd(119, 4, 4), lsd(198, 4), lsd(198, 14)
BALANCE = lsd(48, 2, 9)

# Readings R1 and R2, in shillings per dollar
VCY, COLUMNS = F(6), F(10)


def main() -> None:
    described = sum(d for d, _ in BILLS.values())
    in_columns = sum(c for _, c in BILLS.values())

    # Evidence for the readings inside the source
    expect("R1", BILLS["S1"][0] / VCY, "225.81")
    expect("R2", BILLS["S1"][1] / COLUMNS, "225.81")
    for key, (description, columns) in BILLS.items():
        expect(f"R3 {key}", description * COLUMNS / VCY, columns, PENNY)
    expect("recorded total", in_columns, RECORDED_TOTAL, F(0))
    expect("tobacco price", F(11354, 100) * 21, TOBACCO, PENNY)

    expect("Q1 columns", in_columns / COLUMNS, "642.425", F(0))
    expect("Q1 description total", described, lsd(192, 14, F(13, 2)), F(0))
    expect("Q1 description", described / VCY, "642.42")
    expect("Q2 forbidden sum", described + in_columns, lsd(513, 18, F(19, 2)), F(0))
    expect("Q2 double count", described / VCY + in_columns / COLUMNS, "1284.85")
    expect("Q3 dollars", BALANCE / VCY, "160.46")
    expect("Q3 columns", BALANCE * COLUMNS / VCY, lsd(80, 4, 7), PENNY)
    expect("Q4 description", TOBACCO / VCY, "397.39")
    expect("Q4 as written", TOBACCO_COLUMNS / COLUMNS, "396.40")
    expect("Q4 corrected", TOBACCO_CORRECTED / COLUMNS, "397.40")

    # Q5b replaces six shillings by eight
    changed = F(8)
    expect("Q5b S1", BILLS["S1"][0] / changed, "169.36")
    expect("Q5b Q1", described / changed, "481.82")
    expect("Q5b Q3", BALANCE / changed, "120.34")
    expect("Q5b Q4", TOBACCO / changed, "298.04")

    print("CASE-STAG-001: all stated figures follow from the entries and readings.")


if __name__ == "__main__":
    main()
