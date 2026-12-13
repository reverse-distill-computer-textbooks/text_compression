# Run the adaptive prediction lab

Both implementations score the same binary trace with two adaptive Laplace (add-one) models. Order zero has a single count row; order one uses the previous bit and a separate start row. Compute the probability **before** updating the row. This lets a decoder with the same initial state make the same prediction using only symbols it has already decoded.

```sh
python3 examples/python/adaptive.py
python3 -m unittest discover -s examples/python
rustc --edition=2021 examples/rust/adaptive.rs -o /tmp/text-adaptive
/tmp/text-adaptive
rustc --edition=2021 --test examples/rust/adaptive.rs -o /tmp/test-text-adaptive
/tmp/test-text-adaptive
```

Pass one quoted binary trace (including an empty string) to both demos for a custom input. The default alternating trace favors order one, which can learn which bit follows each context. Try 32 zeroes: the global model now benefits from pooling all observations immediately, while the order-one model pays for the separate start row.

The reported quantity is **ideal codelength**, the sum of chronological negative log probabilities, in bits. It is not the size of a compressed file: the lab emits no encoded payload or framing. This is not PPM. It uses additive smoothing in the active context, not escape events and backoff.

Tests enumerate all 2,047 binary strings of length zero through ten, in both modes. The independently grouped oracle uses the exact identity `z! o! / (z + o + 1)!` for the product of add-one probabilities within a row, with overlapping adjacent pairs counted in the order-one oracle. Output probabilities must match exactly; log loss is checked to numerical tolerance.
