# B. Build evidence with a diverse compression corpus

The book's appendix documents its experiment inputs. The historical [Calgary corpus listing](https://links.uwaterloo.ca/oldwebsite/calgary.corpus.html) is a route to the original benchmark family; identify the exact files used rather than assuming every redistribution contains the same selection. A corpus is a measurement instrument, not a probability distribution over every file you will ever see.

## Pick input families before tuning

Start with prose, source code, structured records, and a binary or hard-to-compress control. Include small records to expose framing overhead. If the intended use is telemetry from new devices, split by device or collection period rather than shuffling nearly identical lines into training and evaluation. Add a contemporary, properly licensed suite, but report it separately from the historical set.

## Record enough to make the comparison repeatable

Use a manifest of filename, exact bytes, hash, input family, provenance, and the experiment split. For comparison, pin executable version and options, record restarts, and decide before running whether headers and other side data count. Report per-file results and bytes-weighted totals. Decode independently where feasible; at minimum verify each decoded file against the byte hash of the original.

**Worked comparison:** For inputs of 256, 1,024 and 4,096 bytes, suppose one implementation yields 160, 440 and 1,680 stored bytes, including headers. The combined rate is 8(160+440+1,680)/(256+1,024+4,096) ≈ 3.393 bits per byte. The first file alone is 5 bits per byte. Report both if latency-sensitive users mostly send short records; the headline rate is dominated by the largest file.

## Review and reading notes

- **Why hash inputs and not only compare lengths?** A format conversion or newline change can preserve broad content while invalidating an exact historical comparison.
- **Should you compare a historical implementation on a current dataset?** Yes if labeled as a new experiment. Do not present those numbers as replications of the historical measurements.
