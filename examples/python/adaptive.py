"""Score a binary trace using two synchronized online predictors."""
from math import log2
import sys


def steps(bits: str, order: int):
    """Yield (numerator, denominator) before observing each symbol.

    The order-one model has a separate start row with one pseudocount
    per symbol. Only the active row is updated.
    """
    if order not in (0, 1):
        raise ValueError("order must be 0 or 1")
    if any(bit not in "01" for bit in bits):
        raise ValueError("expected a string of binary digits")
    counts = [[1, 1] for _ in range(3)]
    previous = 2
    for bit in bits:
        symbol = int(bit)
        row = counts[previous if order == 1 else 2]
        yield row[symbol], sum(row)
        row[symbol] += 1
        previous = symbol


def ideal_bits(bits: str, order: int) -> float:
    return sum(log2(total / count) for count, total in steps(bits, order))


def main(args: list[str]) -> int:
    if len(args) > 1:
        print("usage: adaptive.py [BITS]", file=sys.stderr)
        return 2
    bits = args[0] if args else "01" * 16
    try:
        scores = [ideal_bits(bits, order) for order in (0, 1)]
    except ValueError as error:
        print(error, file=sys.stderr)
        return 2
    print(f"symbols={len(bits)}")
    for order, score in enumerate(scores):
        print(f"order{order}_ideal_bits={score:.6f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
