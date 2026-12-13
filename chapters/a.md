# A. Integer codes that spend fewer bits on small values

Phrase lengths, positions, and identifier ranks often cluster near zero. Choose a code for the observed integer distribution and state precisely whether the encoded domain begins at zero or one.

## A.1. Self-delimiting codes without a fixed maximum

A unary code can represent n ≥ 0 as n ones followed by zero. It is cheap for zero but costs 1,001 bits for n = 1,000. Elias gamma coding for positive n puts k zero bits before the k+1-bit binary representation, where k = floor(log₂ n). For n = 19, `0000 10011` costs nine bits. To carry zero, encode n+1. Decoding identifies k before consuming the tail; production interfaces still need length and overflow checks. “Unbounded” describes the math, not the resources a decoder should promise.

## A.2. Phase a binary range instead of leaving unused patterns

For M ≥ 2 equally likely indices, set b = floor(log₂ M) and t = 2^(b+1) − M. Encode 0 ≤ x < t using b bits and all other indices as x+t in b+1 bits. The decoder reads b bits as v: if v<t it returns v; otherwise read a suffix bit s and return 2v+s−t. For M=5 the codebook is `00, 01, 10, 110, 111` and average length is 2.4 bits; a fixed three-bit field leaves three patterns unused. M=1 requires no bits if the decoder already knows M. Both sides must know the same range.

## A.3. Choose integer width in steps

Organize nonnegative ranks into contiguous groups with capacities 2^start, 2^(start+step), and so on. A unary-like group tag announces the width, and the payload holds the rank relative to the group's base. In a bounded scheme, omit a final stop bit in the last group because no wider group is possible. For widths 2, 4, 6, the tags can be `0, 10, 11`; the group ranges are 0–3, 4–19, 20–83. Rank 22 is tag `11` plus six-bit offset `000010`. These are illustrative parameters, not a claim about a file format. **When to use:** A tight concentration of low ranks and wider, less common outliers. Benchmark the tag overhead against a phased field and a universal code.

## Review and reading notes

- **Is `11` enough to decode rank 22?** No. It selects the width; the payload determines the offset.
- **What if input can exceed rank 83?** Choose wider or unbounded groups, or use a separately specified extension. Never wrap silently.
