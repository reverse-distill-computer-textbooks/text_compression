# Text Compression: start here

Use this companion alongside the 1990 edition. Section identifiers point back to the book; headings and explanations here are independently written. For each method ask two separate questions: **what knowledge assigns probability to the next symbol?** and **how does the decoder recognize the encoded result?** A probability model can be tested without implementing a coder; a coder can be tested with a model held fixed.

![The model predicts before observing each symbol; encoder and decoder then update from the same symbol.](images/model-cycle.svg)

## Reading routes

- [Start with modeling](chapters/01.md), [measure surprise](chapters/02.md), then [adapt without a training set](chapters/03.md).
- [Turn probabilities into bits](chapters/05.md), then compare [contexts](chapters/06.md), [state graphs](chapters/07.md), and [phrase dictionaries](chapters/08.md).
- [Compare methods end to end](chapters/09.md), including time, memory, framing, and the consequences of losing synchronization.

## Adaptive prediction lab

Run [Python](examples/python/adaptive.py) and [Rust](examples/rust/adaptive.rs) on the same binary trace. [Python tests](examples/python/test_adaptive.py) use an independent oracle. The first model shares one pair of counts across the entire trace; the second keeps separate pairs after 0, after 1, and at the beginning. Both use **Laplace smoothing**, predict before updating, and count ideal bits with `-log2(p)`. This is an illustration of conditioning and cold start, **not** a PPM implementation or a real bitstream.

On the alternating 32-symbol demo the context model estimates about 9.09 bits, versus 34.21 bits for the model without context. Try a shorter alternating trace, a constant trace, then a seeded random trace of equal length. Seeds and reset boundaries matter. Ask whether more rows help predict the next symbol or just divide the data into smaller samples.

### Run from the repository root

```sh
python3 examples/python/adaptive.py
python3 -m unittest discover -s examples/python -v
rustc --edition=2021 examples/rust/adaptive.rs -o /tmp/text-adaptive
/tmp/text-adaptive
rustc --edition=2021 --test examples/rust/adaptive.rs -o /tmp/text-adaptive-test
/tmp/text-adaptive-test
```

## A check before choosing a compressor

If a new model reduces ideal bits by 32 but requires a 12-byte header, it loses at least 64 bits on that file against the old format, assuming identical other overheads. Measure complete output, and report the input unit (byte, character, or token), block size, restart policy, overhead, runtime, and peak memory. Round-trip correctness is a separate test.
