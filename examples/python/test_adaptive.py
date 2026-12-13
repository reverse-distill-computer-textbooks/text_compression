from fractions import Fraction
from itertools import product
from math import factorial, log2, prod
import unittest

from adaptive import ideal_bits, steps


def row_probability(zeroes: int, ones: int) -> Fraction:
    return Fraction(factorial(zeroes) * factorial(ones),
                    factorial(zeroes + ones + 1))


def batch_probability(bits: str, order: int) -> Fraction:
    if order == 0:
        return row_probability(bits.count("0"), bits.count("1"))
    counts = []
    for before in "01":
        following = [b for a, b in zip(bits, bits[1:]) if a == before]
        counts.append(row_probability(following.count("0"), following.count("1")))
    return prod(counts, start=Fraction(1, 2) if bits else Fraction(1))


class AdaptiveTest(unittest.TestCase):
    def test_exact_mass_and_length_all_binary_traces_through_ten(self):
        for length in range(11):
            totals = [Fraction(), Fraction()]
            for trace in product("01", repeat=length):
                bits = "".join(trace)
                for order in (0, 1):
                    exact = batch_probability(bits, order)
                    self.assertEqual(prod(Fraction(n, d) for n, d in steps(bits, order)), exact)
                    self.assertAlmostEqual(ideal_bits(bits, order), -log2(exact), places=11)
                    totals[order] += exact
            self.assertEqual(totals, [1, 1])

    def test_examples_and_validation(self):
        self.assertEqual(list(steps("0101", 1)), [(1, 2), (1, 2), (1, 2), (2, 3)])
        self.assertLess(ideal_bits("01" * 16, 1), ideal_bits("01" * 16, 0))
        self.assertGreater(ideal_bits("0" * 32, 1), ideal_bits("0" * 32, 0))
        with self.assertRaises(ValueError):
            ideal_bits("100?1", 0)
        with self.assertRaises(ValueError):
            ideal_bits("", 2)


if __name__ == "__main__":
    unittest.main()
